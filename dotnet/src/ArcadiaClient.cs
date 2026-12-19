using System.Collections;
using System.Net;
using System.Net.Http.Json;
using System.Text.RegularExpressions;

namespace Arcadia.ApiClient;

/// <summary>
/// Client of the Arcadia API. The <see cref="HttpClient.BaseAddress"/> of the given client is the URL of the
/// instance, and its <see cref="HttpClient.DefaultRequestHeaders"/> are sent with every request, such as an
/// api-key or an Authorization header.
/// </summary>
public sealed partial class ArcadiaClient(HttpClient httpClient)
{
    static readonly JsonSerializerOptions JsonOptions = new()
    {
        DefaultIgnoreCondition = JsonIgnoreCondition.WhenWritingNull,
    };

    sealed record Request(string Method, string Path)
    {
        public (string Name, object? Value)[] PathParameters { get; init; } = [];
        public (string Name, object? Value)[] Query { get; init; } = [];
        public object? Body { get; init; }
        public (string Name, object? Value)[]? Form { get; init; }
    }

    /// <summary>Flattens the collections of parameters and leaves out the null ones</summary>
    static IEnumerable<(string Name, object Value)> Flatten((string Name, object? Value)[] parameters) =>
        parameters.SelectMany(p => p.Value switch
        {
            null => [],
            string or FileUpload => [(p.Name, p.Value)],
            IEnumerable items => items.Cast<object>().Select(item => (p.Name, item)),
            _ => [(p.Name, p.Value)],
        });

    /// <summary>Formats a parameter as it is in JSON, without the quotes of strings</summary>
    static string Format(object value)
    {
        if (value is string s) return s;
        var element = JsonSerializer.SerializeToElement(value, value.GetType(), JsonOptions);
        return element.ValueKind == JsonValueKind.String ? element.GetString()! : element.GetRawText();
    }

    static HttpContent Form((string Name, object? Value)[] parameters)
    {
        var form = new MultipartFormDataContent();
        foreach (var (name, value) in Flatten(parameters))
        {
            if (value is FileUpload file) form.Add(new StreamContent(file.Content), name, file.FileName);
            else form.Add(new StringContent(Format(value)), name);
        }
        return form;
    }

    /// <summary>Sends the request, throwing an <see cref="ApiException"/> on client and server error statuses</summary>
    async Task<HttpResponseMessage> SendAsync(Request request, CancellationToken cancellationToken)
    {
        var path = Regex.Replace(request.Path, @"\{(\w+)\}",
            match => Uri.EscapeDataString(Format(request.PathParameters.First(p => p.Name == match.Groups[1].Value).Value!)));
        var query = string.Join('&', Flatten(request.Query).Select(p => $"{Uri.EscapeDataString(p.Name)}={Uri.EscapeDataString(Format(p.Value))}"));
        using var message = new HttpRequestMessage(new System.Net.Http.HttpMethod(request.Method), query.Length > 0 ? $"{path}?{query}" : path)
        {
            Content = request.Form is { } form ? Form(form) : request.Body is { } body ? JsonContent.Create(body, body.GetType(), options: JsonOptions) : null,
        };
        var response = await httpClient.SendAsync(message, HttpCompletionOption.ResponseHeadersRead, cancellationToken);
        if (response.IsSuccessStatusCode) return response;
        using (response)
        {
            throw new ApiException(response.StatusCode, await response.Content.ReadAsStringAsync(cancellationToken));
        }
    }

    async Task SendWithoutResultAsync(Request request, CancellationToken cancellationToken) =>
        (await SendAsync(request, cancellationToken)).Dispose();

    async Task<T> SendJsonAsync<T>(Request request, CancellationToken cancellationToken)
    {
        using var response = await SendAsync(request, cancellationToken);
        return (await response.Content.ReadFromJsonAsync<T>(JsonOptions, cancellationToken))!;
    }
}

/// <summary>A file sent in a multipart form</summary>
public sealed record FileUpload(Stream Content, string FileName);

/// <summary>Thrown when the server answers with a client or server error status</summary>
public sealed class ApiException(HttpStatusCode statusCode, string content)
    : Exception($"server answered {(int)statusCode} {statusCode}: {content}")
{
    public HttpStatusCode StatusCode { get; } = statusCode;

    /// <summary>The body of the response</summary>
    public string Content { get; } = content;
}
