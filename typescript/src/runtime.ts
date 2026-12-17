export interface Configuration {
    /** URL of the Arcadia instance, without a trailing slash */
    basePath?: string;
    /** Sent as a bearer token, or the function returning it */
    accessToken?: string | (() => string | Promise<string>);
    /** Sent with every request, such as `{ 'api-key': key }` */
    headers?: HeadersInit;
    fetchApi?: typeof fetch;
}

/** Thrown when the server answers with a client or server error status */
export class ResponseError extends Error {
    override name = 'ResponseError';

    constructor(public response: Response) {
        super(`server answered ${response.status} ${response.statusText}`);
    }
}

interface RequestParts {
    path?: Record<string, unknown>;
    query?: Record<string, unknown>;
    body?: unknown;
    form?: Record<string, unknown>;
}

export class BaseAPI {
    constructor(protected configuration: Configuration = {}) {}

    /** Arrays in query strings are sent as repeated `key[]` parameters, null and undefined values are left out */
    protected async send(method: string, path: string, parts: RequestParts, init?: RequestInit): Promise<Response> {
        const { basePath = '', accessToken, headers, fetchApi = fetch } = this.configuration;
        const query = new URLSearchParams();
        for (const [key, value] of Object.entries(parts.query ?? {})) {
            if (Array.isArray(value)) {
                for (const item of value) query.append(`${key}[]`, String(item));
            } else if (value != null) {
                query.append(key, String(value));
            }
        }
        const search = query.toString();
        const url = basePath + path.replace(/{(\w+)}/g, (_, name) => encodeURIComponent(String(parts.path?.[name]))) + (search ? `?${search}` : '');

        const requestHeaders = new Headers(headers);
        new Headers(init?.headers).forEach((value, key) => requestHeaders.set(key, value));
        if (accessToken) {
            requestHeaders.set('Authorization', `Bearer ${typeof accessToken === 'function' ? await accessToken() : accessToken}`);
        }
        let body: BodyInit | undefined;
        if (parts.form) {
            const form = new FormData();
            for (const [key, value] of Object.entries(parts.form)) {
                if (value != null) form.append(key, value instanceof Blob ? value : String(value));
            }
            body = form;
        } else if (parts.body !== undefined) {
            requestHeaders.set('Content-Type', 'application/json');
            body = JSON.stringify(parts.body);
        }

        const response = await fetchApi(url, { ...init, method, headers: requestHeaders, body });
        if (!response.ok) throw new ResponseError(response);
        return response;
    }
}
