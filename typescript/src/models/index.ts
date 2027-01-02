export interface APIKey {
    created_at: string;
    id: number;
    last_four: string;
    last_used_at?: string | null;
    name: string;
    scopes: Array<APIKeyScope>;
}

/** The groups of endpoints an API key can be allowed to reach. */
export type APIKeyScope = 'user' | 'torrents' | 'requests' | 'forum' | 'wiki';

export interface AddTitleGroupToSeriesRequest {
    series_id: number;
    title_group_id: number;
}

export interface AdventCalendar {
    button_text: string;
    created_at: string;
    created_by_id: number;
    doors: Array<AdventCalendarDoor>;
    id: number;
    late_opening_grace_hours: number;
    late_opening_policy: AdventCalendarLateOpeningPolicy;
    name: string;
    published: boolean;
    staff_notes: string;
    starts_at: string;
    top_message: string;
}

export interface AdventCalendarDoor {
    bonus_points_distribution: AdventCalendarRewardDistribution;
    bonus_points_max: number;
    bonus_points_min: number;
    download_removed_distribution: AdventCalendarRewardDistribution;
    download_removed_max: number;
    download_removed_min: number;
    duration_minutes: number;
    freeleech_tokens_distribution: AdventCalendarRewardDistribution;
    freeleech_tokens_max: number;
    freeleech_tokens_min: number;
    image_url?: string | null;
    invitations_distribution: AdventCalendarRewardDistribution;
    invitations_max: number;
    invitations_min: number;
    /** shown above the passphrase input while the door can be opened */
    locked_message?: string | null;
    name: string;
    opening_message: string;
    passphrase?: string | null;
    staff_notes: string;
    upload_distribution: AdventCalendarRewardDistribution;
    upload_max: number;
    upload_min: number;
    id: number;
    position: number;
}

export interface AdventCalendarDoorForUser {
    ends_at: string;
    id: number;
    image_url?: string | null;
    locked_message?: string | null;
    name: string;
    openable_until: string;
    opening?: AdventCalendarDoorOpeningResult | null;
    position: number;
    requires_passphrase: boolean;
    starts_at: string;
    state: AdventCalendarDoorState;
}

export interface AdventCalendarDoorOpener {
    bonus_points: number;
    download_removed: number;
    freeleech_tokens: number;
    invitations: number;
    opened_at: string;
    upload: number;
    user: UserLiteAvatar;
}

export type AdventCalendarDoorOpenerOrderByColumn = 'opened_at' | 'username' | 'upload' | 'download_removed' | 'freeleech_tokens' | 'invitations' | 'bonus_points';

export interface AdventCalendarDoorOpeningAttempt {
    passphrase?: string | null;
}

export interface AdventCalendarDoorOpeningResult {
    bonus_points: number;
    download_removed: number;
    freeleech_tokens: number;
    invitations: number;
    opening_message: string;
    upload: number;
}

/** sums of the rewards granted by every opening of a door */
export interface AdventCalendarDoorRewardTotals {
    bonus_points: number;
    download_removed: number;
    freeleech_tokens: number;
    invitations: number;
    upload: number;
}

export type AdventCalendarDoorState = 'locked' | 'openable' | 'opened' | 'missed';

export interface AdventCalendarDoorStats {
    openers: PaginatedResultsAdventCalendarDoorOpener;
    /** amount of users who opened the door, regardless of the username filter */
    opening_count: number;
    reward_totals: AdventCalendarDoorRewardTotals;
}

export type AdventCalendarLateOpeningPolicy = 'during_door_window' | 'grace_period' | 'until_event_end';

export interface AdventCalendarLite {
    door_count: number;
    id: number;
    name: string;
    published: boolean;
    starts_at: string;
    total_duration_minutes: number;
}

export type AdventCalendarRewardDistribution = 'linear' | 'gaussian' | 'logarithmic';

export interface AffiliatedArtistHierarchy {
    artist: Artist;
    artist_id: number;
    created_at: string;
    created_by_id: number;
    id: number;
    nickname?: string | null;
    roles: Array<ArtistRole>;
    title_group_id: number;
}

export interface AffiliatedArtistLite {
    artist_id: number;
    name: string;
}

export interface AffiliatedEntityHierarchy {
    created_at: string;
    created_by_id: number;
    entity: Entity;
    entity_id: number;
    id: number;
    roles: Array<EntityRole>;
    title_group_id: number;
}

/** Announce errors that are reported to the user, the other ones are either
client bugs or can't be attributed to a user */
export type AnnounceErrorCode = 'torrent_client_not_in_whitelist' | 'info_hash_not_found' | 'torrent_is_deleted' | 'peers_per_torrent_per_user_limit' | 'snatch_limit_reached' | 'insufficient_bonus_points';

export interface AppliedTitleGroupTag {
    tag_id: number;
    title_group_id: number;
}

export interface ArcadiaSettings {
    allow_uploader_set_torrent_bonus_points_cost: boolean;
    approved_image_hosts: Array<string>;
    automated_message_on_signup?: string | null;
    automated_message_on_signup_conversation_name?: string | null;
    automated_message_on_signup_locked?: boolean | null;
    automated_message_on_signup_sender_id?: number | null;
    /** Appended to the message automatically sent to an uploader when their torrent is
marked as trumpable after upload. Leave empty to send the notification without it. */
    automated_message_on_torrent_marked_trumpable?: string | null;
    available_shop_items: Array<AvailableShopItem>;
    bonus_points_alias: string;
    bonus_points_decimal_places: number;
    bonus_points_given_on_upload: number;
    bonus_points_per_endpoint: Array<BonusPointsEndpoint>;
    /** When disabled, a user who already has activity on a torrent is never charged its bonus
points snatch cost again when snatching it anew. */
    charge_bonus_points_on_resnatch: boolean;
    custom_footer?: string | null;
    custom_js_code?: string | null;
    default_css_sheet_name: string;
    default_torrent_bonus_points_cost: number;
    default_user_bonus_points_on_registration: number;
    default_user_downloaded_on_registration: number;
    default_user_freeleech_tokens_on_registration: number;
    default_user_uploaded_on_registration: number;
    display_image_host_drag_and_drop: boolean;
    displayable_user_stats: Array<DisplayableUserStats>;
    displayed_top_bar_stats: Array<DisplayedTopBarStats>;
    global_download_factor: number;
    /** Site-wide factor (percentage, 100 = unchanged) applied to the bonus points a snatcher is
charged when snatching a torrent. */
    global_snatch_bonus_points_cost_factor: number;
    /** Site-wide factor (percentage, 100 = unchanged) applied to the bonus points the uploader or
current seeders receive when a torrent is snatched. */
    global_snatch_bonus_points_reward_factor: number;
    global_upload_factor: number;
    /** How long after the notification a pending hit and run is confirmed, unless the user
seeds the torrent again. */
    hit_and_run_confirmation_after_hours: number;
    /** How long a user can stop seeding a torrent before reaching the seed time requirement,
until they are notified of a pending hit and run. */
    hit_and_run_notification_after_hours: number;
    hit_and_run_warning_duration_days: number;
    /** Sent to the users warned for their hit and runs, required when there is a threshold. */
    hit_and_run_warning_message?: string | null;
    /** Amount of confirmed hit and runs at which a user is warned, each one only counts towards a
single warning. Leave empty to never warn. */
    hit_and_run_warning_threshold?: number | null;
    inactive_user_ban_after_days?: number | null;
    invitation_expiration_days: number;
    irc_webchat_default_channels: Array<string>;
    irc_webchat_enabled: boolean;
    logo_subtitle?: string | null;
    min_amount_tags_title_group: number;
    open_signups: boolean;
    rating_icons: Array<RatingIcon>;
    reseed_requestable_after_hours: number;
    /** When enabled, a torrent seeded from several clients by the same user is rewarded once per
client instead of once per torrent. */
    reward_bonus_points_per_seeding_client: boolean;
    /** How long a snatched torrent must be seeded. Leave empty to disable the hit and runs. */
    seed_time_requirement_hours?: number | null;
    shop_freeleech_token_base_price: number;
    shop_freeleech_token_discount_tiers: Array<FreeleechTokenDiscountTier>;
    shop_upload_base_price_per_gb: number;
    shop_upload_discount_tiers: Array<UploadDiscountTier>;
    snatched_torrent_bonus_points_transferred_to?: SnatchedTorrentBonusPointsTransferredTo | null;
    /** When enabled, a user can only rate a title group after snatching or seeding one of
its torrents. */
    title_group_rating_requires_snatch_or_seeding: boolean;
    torrent_bonus_points_cost_max: number;
    torrent_bonus_points_cost_min: number;
    torrent_max_release_date_allowed?: string | null;
    torrent_request_vote_currencies: Array<TorrentRequestVoteCurrency>;
    /** When enabled, users without two factor authentication are sent to its setup page until
they enable it, and cannot disable it anymore. */
    two_factor_authentication_required: boolean;
    upload_page_top_text?: string | null;
    /** When enabled, creating new title groups, edition groups and torrents is rejected. */
    uploads_disabled: boolean;
    /** Shown on the upload page while uploads are disabled. Leave empty to show a generic notice. */
    uploads_disabled_message?: string | null;
    user_class_name_on_signup: string;
    /** Shown before the user rating of a title group in the torrent search, e.g. "ACV: 47%". */
    user_rating_label: string;
}

export interface Artist {
    aliases: Array<string>;
    created_at: string;
    created_by_id: number;
    description: string;
    edition_groups_amount: number;
    external_links: Array<string>;
    id: number;
    leechers_amount: number;
    name: string;
    pictures: Array<string>;
    seeders_amount: number;
    snatches_amount: number;
    title_groups_amount: number;
    torrents_amount: number;
    total_size: number;
}

export interface ArtistEnriched {
    artist: Artist;
    is_subscribed_to_title_groups: boolean;
    related_threads: Array<RelatedForumThread>;
    tags: { [key: string]: number; };
    title_group_stats: TitleGroupStatsResponse;
}

export interface ArtistLite {
    aliases: Array<string>;
    id: number;
    name: string;
    pictures: Array<string>;
}

export type ArtistRole = 'main' | 'guest' | 'producer' | 'director' | 'cinematographer' | 'actor' | 'writer' | 'composer' | 'remixer' | 'conductor' | 'dj_compiler' | 'arranger' | 'host' | 'author' | 'illustrator' | 'editor' | 'developer' | 'designer' | 'creator' | 'performer' | 'presenter' | 'contributor' | 'narrator' | 'translator' | 'executive_producer' | 'co_executive_producer' | 'co_producer' | 'series_director' | 'screenplay' | 'teleplay' | 'story' | 'series_composition';

export type ArtistSearchOrderByColumn = 'name' | 'created_at' | 'title_groups_amount';

export interface ArtistSearchResult {
    aliases: Array<string>;
    created_at: string;
    created_by_id: number;
    id: number;
    name: string;
    pictures: Array<string>;
    title_groups_amount: number;
}

export interface ArtistSubscription {
    aliases: Array<string>;
    id: number;
    name: string;
    pictures: Array<string>;
    subscribed_at: string;
}

export type AudioBitrateSampling = '64' | '128' | '192' | '256' | '320' | 'APS (VBR)' | 'V2 (VBR)' | 'V1 (VBR)' | 'APX (VBR)' | 'V0 (VBR)' | 'Lossless' | '24bit Lossless' | 'DSD64' | 'DSD128' | 'DSD256' | 'DSD512' | 'Other';

export type AudioChannels = '1.0' | '2.0' | '2.1' | '5.0' | '5.1' | '7.1';

export type AudioCodec = 'mp2' | 'mp3' | 'aac' | 'ac3' | 'dts' | 'flac' | 'pcm' | 'true-hd' | 'opus' | 'dsd' | 'cook' | 'wma';

export type AvailableShopItem = 'upload_amount' | 'freeleech_tokens' | 'user_class_promotion';

export interface AwardUserBadge201Response {
    data: UserEarnedBadge;
    side_effects: Array<SideEffect>;
}

export interface BonusPointsEndpoint {
    amount: number;
    method: HttpMethod;
    path_prefix: string;
    probability: number;
}

export interface BonusPointsLog {
    action: BonusPointsLogAction;
    amount: number;
    created_at: string;
    details?: string | null;
    item_id?: number | null;
    user_id: number;
}

export type BonusPointsLogAction = 'snatch_cost_deduction' | 'snatch_cost_received_as_uploader' | 'snatch_cost_received_as_seeder' | 'torrent_upload_reward' | 'torrent_request_vote_spent' | 'torrent_request_fill_reward' | 'torrent_request_vote_refund' | 'torrent_request_unfill_clawback' | 'gift_sent' | 'gift_received' | 'seedtime_reward' | 'side_effect_reward' | 'shop_purchase_upload' | 'shop_purchase_freeleech_tokens' | 'shop_purchase_promotion' | 'advent_calendar_door_reward';

export type BonusPointsLogOrderByColumn = 'created_at' | 'amount' | 'action';

export type BookFormat = 'ebook' | 'audiobook';

export interface BuyFreeleechTokensRequest {
    quantity: number;
}

export interface BuyUploadRequest {
    bytes: number;
}

export interface CheckMissingRegistrationIps200Response {
    data: CheckMissingRegistrationIpsResponse;
    side_effects: Array<SideEffect>;
}

export interface CheckMissingRegistrationIpsResponse {
    checked_users_amount: number;
}

export interface CheckUserRegistrationIp200Response {
    data: IpCheck;
    side_effects: Array<SideEffect>;
}

export interface Collage {
    category: CollageCategory;
    cover?: string | null;
    created_at: string;
    created_by_id: number;
    description: string;
    id: number;
    name: string;
    tags: Array<string>;
}

export type CollageCategory = 'Personal' | 'Staff Picks' | 'External' | 'Theme';

export interface CollageEnriched {
    collage: Collage;
    is_subscribed: boolean;
    title_group_stats: TitleGroupStatsResponse;
}

export interface CollageLite {
    cover?: string | null;
    id: number;
    name: string;
}

export type CollageSearchOrderByColumn = 'category' | 'name' | 'entries_amount' | 'created_by' | 'created_at' | 'last_entry_at';

export interface CollageSearchResult {
    category: CollageCategory;
    cover?: string | null;
    created_at: string;
    created_by: UserLite;
    created_by_id: number;
    description: string;
    entries_amount: number;
    id: number;
    last_entry_at: string;
    name: string;
    tags: Array<string>;
}

export interface CollageSubscription {
    cover?: string | null;
    id: number;
    name: string;
    subscribed_at: string;
}

/** One emoji used on one piece of content, with its count. */
export interface ContentReaction {
    amount: number;
    emoji_id: number;
    emoji_image_version: number;
    emoji_name: string;
    emoji_unicode_character?: string | null;
    reacted_by_current_user: boolean;
}

export type ContentType = 'movie' | 'video' | 'tv_show' | 'music' | 'podcast' | 'software' | 'book' | 'live_performance' | 'collection';

export interface Conversation {
    created_at: string;
    id: number;
    locked: boolean;
    receiver_id: number;
    receiver_last_seen_at: string;
    sender_id: number;
    sender_last_seen_at: string;
    subject: string;
}

export interface ConversationHierarchy {
    created_at: string;
    id: number;
    locked: boolean;
    messages: Array<ConversationMessageHierarchy>;
    receiver: UserLiteAvatar;
    receiver_deleted_at?: string | null;
    receiver_last_seen_at: string;
    sender: UserLiteAvatar;
    sender_deleted_at?: string | null;
    sender_last_seen_at: string;
    subject: string;
}

export interface ConversationMessage {
    content: string;
    conversation_id: number;
    created_at: string;
    created_by_id: number;
    id: number;
}

export interface ConversationMessageHierarchy {
    content: string;
    created_at: string;
    created_by: UserLiteAvatar;
    id: number;
}

export type ConversationSearchOrderByColumn = 'created_at' | 'last_message' | 'messages_amount' | 'subject';

export interface ConversationSearchQuery {
    all_conversations: boolean;
    order_by_column: ConversationSearchOrderByColumn;
    order_by_direction: OrderByDirection;
    page: number;
    page_size: number;
    search_term?: string | null;
    search_titles_only: boolean;
    user_id?: number | null;
}

export interface ConversationSearchResult {
    conversation_created_at: string;
    conversation_id: number;
    correspondent_banned: boolean;
    correspondent_id: number;
    correspondent_username: string;
    correspondent_warned: boolean;
    last_message_created_at: string;
    last_message_created_by_id: number;
    last_message_created_by_username: string;
    locked: boolean;
    messages_amount: number;
    receiver_banned: boolean;
    receiver_id: number;
    receiver_last_seen_at?: string | null;
    receiver_username: string;
    receiver_warned: boolean;
    sender_banned: boolean;
    sender_id: number;
    sender_last_seen_at: string;
    sender_username: string;
    sender_warned: boolean;
    subject: string;
}

export interface CountryStatsDataPoint {
    count: number;
    /** ISO 3166-1 alpha-2 */
    country_code: string;
}

export interface CreateAPIKey201Response {
    data: CreatedAPIKey;
    side_effects: Array<SideEffect>;
}

export interface CreateAdventCalendar200Response {
    data: AdventCalendar;
    side_effects: Array<SideEffect>;
}

export interface CreateArtistAffiliation201Response {
    data: Array<AffiliatedArtistHierarchy>;
    side_effects: Array<SideEffect>;
}

export interface CreateArtists201Response {
    data: Array<Artist>;
    side_effects: Array<SideEffect>;
}

export interface CreateConversation201Response {
    data: Conversation;
    side_effects: Array<SideEffect>;
}

export interface CreateConversationMessage201Response {
    data: ConversationMessage;
    side_effects: Array<SideEffect>;
}

export interface CreateForumPoll201Response {
    data: ForumPoll;
    side_effects: Array<SideEffect>;
}

export interface CreateForumPollVote201Response {
    data: ForumPollHierarchy;
    side_effects: Array<SideEffect>;
}

export interface CreateForumThread201Response {
    data: ForumThread;
    side_effects: Array<SideEffect>;
}

export interface CreateGift201Response {
    data: Gift;
    side_effects: Array<SideEffect>;
}

export interface CreateInvitation201Response {
    data: Invitation;
    side_effects: Array<SideEffect>;
}

export interface CreateMassConversation200Response {
    data: MassMessageResult;
    side_effects: Array<SideEffect>;
}

export interface CreateMassGift201Response {
    data: MassGiftResult;
    side_effects: Array<SideEffect>;
}

export interface CreatePasswordResetToken201Response {
    data: GeneratedPasswordResetToken;
    side_effects: Array<SideEffect>;
}

export interface CreateRelatedForumThread {
    forum_thread_id: number;
    item_id: number;
    item_type: SiteHighlightItemType;
}

export interface CreateSiteHighlight {
    alias: string;
    enabled: boolean;
    forum_thread_id: number;
    item_id: number;
    item_type: SiteHighlightItemType;
    position: number;
}

export interface CreateSiteHighlight200Response {
    data: SiteHighlight;
    side_effects: Array<SideEffect>;
}

export interface CreateStaffPM201Response {
    data: StaffPm;
    side_effects: Array<SideEffect>;
}

export interface CreateStaffPMMessage201Response {
    data: StaffPmMessage;
    side_effects: Array<SideEffect>;
}

export interface CreateTitleGroupComment201Response {
    data: TitleGroupComment;
    side_effects: Array<SideEffect>;
}

export interface CreateTitleGroupRating201Response {
    data: TitleGroupRating;
    side_effects: Array<SideEffect>;
}

export interface CreateTorrentReport200Response {
    data: TorrentReport;
    side_effects: Array<SideEffect>;
}

export interface CreateTorrentRequest201Response {
    data: TorrentRequest;
    side_effects: Array<SideEffect>;
}

export interface CreateTorrentRequestComment201Response {
    data: TorrentRequestComment;
    side_effects: Array<SideEffect>;
}

export interface CreateTorrentRequestVote201Response {
    data: TorrentRequestVote;
    side_effects: Array<SideEffect>;
}

export interface CreateTwoFactorAuthenticationSecret200Response {
    data: TwoFactorAuthenticationSecret;
    side_effects: Array<SideEffect>;
}

export interface CreateUserApplication201Response {
    data: UserApplication;
    side_effects: Array<SideEffect>;
}

export interface CreateUserClass201Response {
    data: UserClass;
    side_effects: Array<SideEffect>;
}

export interface CreateUserStaffNote201Response {
    data: UserStaffNoteWithAuthor;
    side_effects: Array<SideEffect>;
}

/** An API key right after its creation, the only time its value is known to the user. */
export interface CreatedAPIKey {
    api_key: APIKey;
    value: string;
}

export interface CssSheet {
    created_at: string;
    created_by_id: number;
    css: string;
    name: string;
    preview_image_url: string;
}

export interface CssSheetsEnriched {
    css_sheets: Array<CssSheet>;
    default_sheet_name: string;
}

export interface DeleteArtistQuery {
    artist_id: number;
}

export interface DeleteCollageEntriesQuery {
    collage_id: number;
    title_group_id: number;
}

export interface DeleteCollageQuery {
    collage_id: number;
}

export interface DeleteConversationsForm {
    conversation_ids: Array<number>;
}

export interface DeleteEditionGroupQuery {
    edition_group_id: number;
}

export interface DeleteEmptyTitleGroups200Response {
    data: DeleteEmptyTitleGroupsResponse;
    side_effects: Array<SideEffect>;
}

export interface DeleteEmptyTitleGroupsRequest {
    /** Only delete title groups created at or after this date */
    created_after?: string | null;
    /** Only delete title groups created strictly before this date */
    created_before?: string | null;
    /** Only delete these title groups among the empty ones, all of them if not given */
    title_group_ids?: Array<number> | null;
}

export interface DeleteEmptyTitleGroupsResponse {
    deleted_title_groups_amount: number;
}

export interface DeleteForumCategoryQuery {
    id: number;
}

export interface DeleteForumPostQuery {
    id: number;
}

export interface DeleteForumSubCategoryQuery {
    id: number;
}

export interface DeleteForumThreadQuery {
    id: number;
}

export interface DeleteRelatedForumThreadQuery {
    forum_thread_id: number;
    item_id: number;
    item_type: SiteHighlightItemType;
}

export interface DeleteTitleGroupQuery {
    title_group_id: number;
}

export interface DeleteTitleGroupTagRequest {
    deletion_reason: string;
    id: number;
}

export interface DeleteTorrentReportQuery {
    torrent_report_id: number;
}

export interface DeleteUserClass {
    target_class_name: string;
}

export interface DeleteUserEditChangeLogQuery {
    id: number;
}

export interface DeletedDonation {
    id: number;
}

export interface DisableTwoFactorAuthentication {
    password: string;
    two_factor_authentication: TwoFactorAuthenticationCode;
}

export type DisplayableUserStats = 'uploaded' | 'real_uploaded' | 'downloaded' | 'real_downloaded' | 'ratio' | 'title_groups' | 'edition_groups' | 'torrents' | 'forum_posts' | 'forum_threads' | 'title_group_comments' | 'title_group_ratings' | 'request_comments' | 'artist_comments' | 'seeding' | 'leeching' | 'snatched' | 'seeding_size' | 'requests_filled' | 'collages_started' | 'requests_voted' | 'average_seeding_time' | 'invited' | 'invitations' | 'bonus_points' | 'freeleech_tokens' | 'current_streak' | 'highest_streak' | 'joined_at' | 'last_seen';

export type DisplayedTopBarStats = 'uploaded' | 'downloaded' | 'ratio' | 'torrents' | 'forum_posts' | 'seeding' | 'leeching' | 'seeding_size' | 'average_seeding_time' | 'bonus_points' | 'freeleech_tokens' | 'current_streak';

export interface Donation {
    amount: number;
    created_at: string;
    created_by_id: number;
    donated_at: string;
    donated_by_id: number;
    id: number;
    note?: string | null;
}

export type DonationOrderBy = 'donated_at' | 'created_at' | 'amount';

export interface DonationSearchResult {
    amount: number;
    created_at: string;
    created_by: UserLiteAvatar;
    created_by_id: number;
    donated_at: string;
    donated_by: UserLiteAvatar;
    donated_by_id: number;
    id: number;
    note?: string | null;
}

export interface EditArtist200Response {
    data: Artist;
    side_effects: Array<SideEffect>;
}

export interface EditCSSSheet200Response {
    data: CssSheet;
    side_effects: Array<SideEffect>;
}

export interface EditCollage200Response {
    data: Collage;
    side_effects: Array<SideEffect>;
}

export interface EditDonation200Response {
    data: Donation;
    side_effects: Array<SideEffect>;
}

export interface EditEditionGroup200Response {
    data: EditionGroup;
    side_effects: Array<SideEffect>;
}

export interface EditEmoji200Response {
    data: Emoji;
    side_effects: Array<SideEffect>;
}

export interface EditForumCategory200Response {
    data: ForumCategory;
    side_effects: Array<SideEffect>;
}

export interface EditForumPost200Response {
    data: ForumPost;
    side_effects: Array<SideEffect>;
}

export interface EditForumSubCategory200Response {
    data: ForumSubCategory;
    side_effects: Array<SideEffect>;
}

export interface EditForumThread200Response {
    data: ForumThreadEnriched;
    side_effects: Array<SideEffect>;
}

export interface EditMasterGroup200Response {
    data: MasterGroup;
    side_effects: Array<SideEffect>;
}

export interface EditSeries200Response {
    data: Series;
    side_effects: Array<SideEffect>;
}

export interface EditSiteHighlight {
    alias?: string | null;
    enabled?: boolean | null;
    forum_thread_id?: number | null;
    item_id?: number | null;
    item_type?: SiteHighlightItemType | null;
    position?: number | null;
    remove_previous_related_thread: boolean;
}

export interface EditTitleGroup200Response {
    data: TitleGroup;
    side_effects: Array<SideEffect>;
}

export interface EditTitleGroupTag200Response {
    data: TitleGroupTag;
    side_effects: Array<SideEffect>;
}

export interface EditTorrent200Response {
    data: Torrent;
    side_effects: Array<SideEffect>;
}

export interface EditTorrentUpDownFactors {
    download_factor: number;
    torrent_id: number;
    upload_factor: number;
}

export interface EditUserBadge200Response {
    data: UserBadge;
    side_effects: Array<SideEffect>;
}

export interface EditUserBadgeCategory200Response {
    data: UserBadgeCategory;
    side_effects: Array<SideEffect>;
}

export interface EditWikiArticle200Response {
    data: WikiArticle;
    side_effects: Array<SideEffect>;
}

export interface EditedArtist {
    aliases: Array<string>;
    description: string;
    external_links: Array<string>;
    id: number;
    name: string;
    pictures: Array<string>;
}

export interface EditedCollage {
    category: CollageCategory;
    cover?: string | null;
    description: string;
    id: number;
    name: string;
    tags: Array<string>;
}

export interface EditedCssSheet {
    css: string;
    name: string;
    old_name: string;
    preview_image_url: string;
}

export interface EditedDonation {
    amount: number;
    donated_at: string;
    donated_by_id: number;
    id: number;
    note?: string | null;
}

export interface EditedEditionGroup {
    book_format?: BookFormat | null;
    catalogue_number?: string | null;
    isbn_13?: string | null;
    location?: string | null;
    record_label?: string | null;
    covers: Array<string>;
    description?: string | null;
    distributor?: string | null;
    external_links: Array<string>;
    id: number;
    name?: string | null;
    release_date: string | null;
    release_date_only_year_known: boolean;
    source?: Source | null;
}

export interface EditedForumCategory {
    allowed_user_ids: Array<number>;
    id: number;
    minimum_user_class_name?: string | null;
    name: string;
}

export interface EditedForumPost {
    content: string;
    id: number;
    locked: boolean;
    sticky: boolean;
}

export interface EditedForumSubCategory {
    allowed_user_ids: Array<number>;
    id: number;
    minimum_user_class_name?: string | null;
    name: string;
    new_threads_restricted: boolean;
    thread_sort_by: ForumThreadSortBy;
    thread_sort_direction: ForumThreadSortDirection;
}

export interface EditedForumThread {
    forum_sub_category_id: number;
    id: number;
    locked: boolean;
    name: string;
}

export interface EditedMasterGroup {
    external_links: Array<string>;
    id: number;
    name: string;
}

export interface EditedSeries {
    banners: Array<string>;
    covers: Array<string>;
    description: string;
    id: number;
    name: string;
}

export interface EditedTitleGroup {
    category?: TitleGroupCategory | null;
    content_type: ContentType;
    country_from?: string | null;
    covers: Array<string>;
    description: string;
    external_links: Array<string>;
    id: number;
    name: string;
    name_aliases: Array<string>;
    original_language?: Language | null;
    original_release_date: string | null;
    original_release_date_only_year_known: boolean;
    platform?: Platform | null;
    screenshots: Array<string>;
    tagline?: string | null;
    trailers: Array<string>;
}

export interface EditedTitleGroupBookmark {
    description?: string | null;
    id: number;
}

export interface EditedTitleGroupComment {
    content: string;
    locked: boolean;
}

export interface EditedTitleGroupRating {
    comment?: string | null;
    rating: number;
}

export interface EditedTitleGroupTag {
    id: number;
    name: string;
    synonyms: Array<string>;
}

export interface EditedTorrent {
    /** in kb/s */
    audio_bitrate?: number | null;
    audio_bitrate_sampling?: AudioBitrateSampling | null;
    audio_channels?: AudioChannels | null;
    audio_codec?: AudioCodec | null;
    /** in seconds */
    duration?: number | null;
    languages: Array<Language>;
    subtitle_languages: Array<Language>;
    version?: string | null;
    video_codec?: VideoCodec | null;
    video_resolution?: VideoResolution | null;
    video_resolution_other_x?: number | null;
    video_resolution_other_y?: number | null;
    bonus_points_snatch_cost: number;
    container: string;
    description?: string | null;
    edition_group_id: number;
    extra_text?: string | null;
    extras: Array<Extras>;
    features: Array<Features>;
    id: number;
    logs: Array<string>;
    mediainfo?: string | null;
    release_group?: string | null;
    release_name?: string | null;
    trumpable?: string | null;
    uploaded_as_anonymous: boolean;
}

export interface EditedUser {
    avatar?: string | null;
    /** required to change the email, as it is where account recovery is sent */
    current_password?: string | null;
    description: string;
    email: string;
}

export interface EditedUserBadge {
    badge_type: UserBadgeType;
    category_id: number;
    criteria?: UserBadgeCriteria | null;
    description: string;
    id: number;
    image_url: string;
    is_secret: boolean;
    name: string;
    revoke_when_criteria_unmet: boolean;
}

export interface EditedUserBadgeCategory {
    id: number;
    name: string;
}

export interface EditedUserClass {
    automatic_demotion: boolean;
    automatic_promotion: boolean;
    max_snatches_per_day?: number | null;
    name: string;
    new_permissions: Array<UserPermission>;
    previous_user_class?: string | null;
    promotion_allowed_while_warned: boolean;
    promotion_cost_bonus_points: number;
    required_account_age_in_days: number;
    required_average_seeding_time_in_hours: number;
    required_downloaded: number;
    required_forum_posts: number;
    required_forum_posts_in_unique_threads: number;
    required_ratio: number;
    required_seeding_size: number;
    required_title_group_comments: number;
    required_torrent_snatched: number;
    required_torrent_uploads: number;
    required_torrent_uploads_in_unique_title_groups: number;
    required_uploaded: number;
}

export interface EditedUserStaffNote {
    content: string;
}

export interface EditedWikiArticle {
    body: string;
    id: number;
    title: string;
}

export interface EditionGroup {
    covers: Array<string>;
    created_at: string;
    created_by_id: number;
    description?: string | null;
    details: EditionGroupDetails;
    distributor?: string | null;
    external_links: Array<string>;
    id: number;
    name?: string | null;
    release_date: string | null;
    release_date_only_year_known: boolean;
    source?: Source | null;
    title_group_id: number;
    updated_at: string;
}

/** The columns of the attributes that only exist for some content types, as sent by the client */
export interface EditionGroupAttributes {
    book_format?: BookFormat | null;
    catalogue_number?: string | null;
    isbn_13?: string | null;
    location?: string | null;
    record_label?: string | null;
}

/** The attributes of an edition group that depend on the content type of its title group */
export type EditionGroupDetails = EditionGroupDetailsOneOf | EditionGroupDetailsOneOf1 | EditionGroupDetailsOneOf2 | EditionGroupDetailsOneOf3 | EditionGroupDetailsOneOf4 | EditionGroupDetailsOneOf5 | EditionGroupDetailsOneOf6 | EditionGroupDetailsOneOf7 | EditionGroupDetailsOneOf8;

export interface EditionGroupDetailsOneOf {
    content_type: 'movie';
}

export interface EditionGroupDetailsOneOf1 {
    content_type: 'video';
}

export interface EditionGroupDetailsOneOf2 {
    content_type: 'tv_show';
}

export interface EditionGroupDetailsOneOf3 {
    catalogue_number?: string | null;
    content_type: 'music';
    record_label?: string | null;
}

export interface EditionGroupDetailsOneOf4 {
    content_type: 'podcast';
}

export interface EditionGroupDetailsOneOf5 {
    content_type: 'software';
}

export interface EditionGroupDetailsOneOf6 {
    book_format: BookFormat;
    content_type: 'book';
    isbn_13?: string | null;
}

export interface EditionGroupDetailsOneOf7 {
    content_type: 'live_performance';
    location?: string | null;
}

export interface EditionGroupDetailsOneOf8 {
    content_type: 'collection';
}

export interface EditionGroupHierarchy {
    covers: Array<string>;
    created_at: string;
    created_by_id: number;
    description?: string | null;
    details: EditionGroupDetails;
    distributor?: string | null;
    external_links: Array<string>;
    id: number;
    name?: string | null;
    release_date: string | null;
    release_date_only_year_known: boolean;
    source?: Source | null;
    title_group_id: number;
    torrents: Array<TorrentHierarchy>;
    updated_at: string;
}

export interface EditionGroupHierarchyLite {
    covers: Array<string>;
    details: EditionGroupDetails;
    distributor?: string | null;
    id: number;
    name?: string | null;
    release_date: string | null;
    release_date_only_year_known: boolean;
    source?: Source | null;
    title_group_id: number;
    torrents: Array<TorrentHierarchyLite>;
}

export interface EditionGroupInfoLite {
    details: EditionGroupDetails;
    distributor?: string | null;
    id: number;
    name?: string | null;
    release_date: string | null;
    release_date_only_year_known: boolean;
    source?: Source | null;
}

export interface Emoji {
    /** Disabled emojis are hidden from the reaction picker, but existing reactions using them
are still returned and counted. */
    enabled: boolean;
    id: number;
    /** Seconds since the unix epoch of the last edit, used to build a cache busting image URL. */
    image_version: number;
    name: string;
    sort_order: number;
    /** Set when the emoji is a unicode character, null when it is a stored image. */
    unicode_character?: string | null;
}

export interface EmojiEnabledUpdate {
    enabled: boolean;
    id: number;
}

export interface EmojiUsage {
    emoji_id: number;
    reactions_amount: number;
}

export interface EmptyTitleGroupsResponse {
    amount: number;
    title_groups: Array<TitleGroupHierarchyLite>;
}

export interface EnableTwoFactorAuthentication {
    /** current code of the TOTP app, proving it was set up with the secret */
    code: string;
    /** secret returned by the creation endpoint */
    secret: string;
}

export interface EnableTwoFactorAuthentication200Response {
    data: EnabledTwoFactorAuthentication;
    side_effects: Array<SideEffect>;
}

export interface EnabledTwoFactorAuthentication {
    /** single use codes replacing the TOTP app when it is lost, only shown once */
    recovery_codes: Array<string>;
    /** tokens keeping the current session open, as every other session is closed */
    tokens: LoginResponse;
}

export interface Entity {
    created_at: string;
    created_by_id: number;
    description: string;
    id: number;
    name: string;
    pictures: Array<string>;
}

export type EntityRole = 'producer' | 'developer' | 'designer' | 'label' | 'network';

export interface ExternalDBData {
    affiliated_artists: Array<AffiliatedArtistHierarchy>;
    edition_group?: UserCreatedEditionGroup | null;
    /** The title group already having the link. When `title_group` is given as well, the link is one
shared by its master group, so the title can still be uploaded for another platform. */
    existing_title_group_id?: number | null;
    title_group?: UserCreatedTitleGroup | null;
}

export interface ExternalSource {
    id: string;
    placeholder: string;
    /** The websites the source accepts links from, each with the content types it supports.
The interface shows the input for any content type supported by at least one of them,
and lists them next to it once the source holds more than one. */
    sources: { [key: string]: Array<ContentType>; };
}

export type Extras = 'booklet' | 'manual' | 'behind_the_scenes' | 'deleted_scenes' | 'featurette' | 'trailer' | 'other';

export type Features = 'HDR' | 'HDR 10' | 'HDR 10+' | 'DV' | 'Commentary' | 'Remux' | '3D' | 'OCR' | 'Cue';

export interface FetchMissingPublicRatings200Response {
    data: FetchMissingPublicRatingsResponse;
    side_effects: Array<SideEffect>;
}

export interface FetchMissingPublicRatingsResponse {
    /** the (external link, provider) rows created or reassigned to another provider, the provider
never having been asked about the link */
    created_ratings_amount: number;
}

/** The values of an edited field before and after the edit, only documents the entries of `edits` */
export interface FieldEdit {
    _new: any | null;
    old: any | null;
}

export interface FillTorrentRequest200Response {
    data: TorrentRequestFillResponse;
    side_effects: Array<SideEffect>;
}

export interface ForumCategory {
    created_at: string;
    created_by_id: number;
    id: number;
    /** only users of this class or of a class promoted from it see the category, every class when null */
    minimum_user_class_name?: string | null;
    name: string;
    sort_order: number;
}

/** A forum category along with the users allowed in it regardless of their class */
export interface ForumCategoryEnriched {
    created_at: string;
    created_by_id: number;
    id: number;
    /** only users of this class or of a class promoted from it see the category, every class when null */
    minimum_user_class_name?: string | null;
    name: string;
    sort_order: number;
    allowed_users: Array<UserLite>;
}

export interface ForumCategoryHierarchy {
    id: number;
    minimum_user_class_name?: string | null;
    name: string;
    sub_categories: Array<ForumSubCategoryHierarchy>;
}

export interface ForumCategoryLite {
    id: number;
    name: string;
}

export interface ForumOverview {
    forum_categories: Array<ForumCategoryHierarchy>;
    latest_posts_in_threads: Array<ForumSearchResult>;
}

export interface ForumPoll {
    created_at: string;
    created_by_id: number;
    forum_thread_id: number;
    id: number;
    question: string;
}

export interface ForumPollHierarchy {
    blank_votes_amount?: number | null;
    created_at: string;
    created_by_id: number;
    has_voted: boolean;
    id: number;
    options: Array<ForumPollOptionResult>;
    question: string;
}

export interface ForumPollOptionResult {
    content: string;
    id: number;
    votes_amount?: number | null;
}

export interface ForumPost {
    content: string;
    created_at: string;
    created_by_id: number;
    forum_thread_id: number;
    id: number;
    locked: boolean;
    sticky: boolean;
    updated_at: string;
}

export interface ForumPostAndThreadName {
    content: string;
    created_at: string;
    created_by_id: number;
    forum_thread_id: number;
    forum_thread_name: string;
    id: number;
    sticky: boolean;
    updated_at: string;
}

export interface ForumPostHierarchy {
    content: string;
    created_at: string;
    created_by: UserLiteAvatar;
    forum_thread_id: number;
    id: number;
    locked: boolean;
    /** Only filled when reading the posts of a thread; empty everywhere else. */
    reactions: Array<ContentReaction>;
    sticky: boolean;
    updated_at: string;
}

/** The users who used one emoji on one forum post. */
export interface ForumPostReactionUsers {
    emoji_id: number;
    /** The real amount of reactions, which can be greater than `users.len()`. */
    total_amount: number;
    /** Capped at 100 entries, oldest reaction first. */
    users: Array<UserLite>;
}

/** Query of the paginated list of every forum post written by a user. */
export interface ForumPostSearchQuery {
    created_by_id: number;
    page: number;
    page_size: number;
}

/** A forum post displayed outside of its thread: it carries the thread, sub category and
category it was written in. */
export interface ForumPostWithLocation {
    content: string;
    created_at: string;
    created_by: UserLiteAvatar;
    forum_thread_id: number;
    id: number;
    locked: boolean;
    /** Only filled when reading the posts of a thread; empty everywhere else. */
    reactions: Array<ContentReaction>;
    sticky: boolean;
    updated_at: string;
    category_id: number;
    category_name: string;
    sub_category_id: number;
    sub_category_name: string;
    thread_name: string;
}

export interface ForumSearchQuery {
    page: number;
    page_size: number;
    thread_name?: string | null;
}

export interface ForumSearchResult {
    category_id: number;
    category_name: string;
    post: string;
    post_created_at: string;
    post_created_by_id: number;
    post_created_by_username: string;
    post_id: number;
    sub_category_id: number;
    sub_category_name: string;
    thread_id: number;
    thread_name: string;
}

export interface ForumStatsDataPoint {
    attribute_value?: string | null;
    count: number;
    period: string;
    total_content_length: number;
}

export type ForumStatsGroupBy = 'none' | 'category' | 'sub_category' | 'thread' | 'user' | 'user_class';

export type ForumStatsMetric = 'threads' | 'posts';

export interface ForumStatsResponse {
    average_post_length: number;
    average_posts_per_thread: number;
    data: Array<ForumStatsDataPoint>;
    total_content_length: number;
    total_posts_created: number;
    total_threads_created: number;
    unique_posters: number;
    unique_thread_creators: number;
}

export interface ForumSubCategory {
    created_at: string;
    created_by_id: number;
    forum_category_id: number;
    id: number;
    /** only users of this class or of a class promoted from it see the sub category, every class when null */
    minimum_user_class_name?: string | null;
    name: string;
    new_threads_restricted: boolean;
    posts_amount: number;
    sort_order: number;
    thread_sort_by: ForumThreadSortBy;
    thread_sort_direction: ForumThreadSortDirection;
    threads_amount: number;
}

export interface ForumSubCategoryAllowedPoster {
    forum_sub_category_id: number;
    user_id: number;
}

export interface ForumSubCategoryHierarchy {
    /** only filled for users who can edit the sub category */
    allowed_users?: Array<UserLite> | null;
    category: ForumCategoryLite;
    id: number;
    is_allowed_poster: boolean;
    is_subscribed: boolean;
    latest_post_in_thread?: ForumThreadPostLite | null;
    minimum_user_class_name?: string | null;
    name: string;
    new_threads_restricted: boolean;
    posts_amount: number;
    thread_sort_by: ForumThreadSortBy;
    thread_sort_direction: ForumThreadSortDirection;
    threads?: Array<ForumThreadHierarchy> | null;
    threads_amount: number;
}

export interface ForumSubCategorySubscription {
    id: number;
    name: string;
    subscribed_at: string;
}

/** Column a user sorts the threads of a forum sub-category by */
export type ForumSubCategoryThreadsOrderByColumn = 'name' | 'created_at' | 'latest_post' | 'posts_amount' | 'views_count';

export interface ForumThread {
    created_at: string;
    created_by_id: number;
    forum_sub_category_id: number;
    id: number;
    /** only stops new replies in the thread, its author can still edit it */
    locked: boolean;
    name: string;
    pinned: boolean;
    posts_amount: number;
    views_count: number;
}

export interface ForumThreadEnriched {
    created_at: string;
    created_by_id: number;
    forum_category_id: number;
    forum_category_name: string;
    forum_sub_category_id: number;
    forum_sub_category_name: string;
    id: number;
    is_subscribed: boolean;
    locked: boolean;
    name: string;
    pinned: boolean;
    posts_amount: number;
    views_count: number;
}

export interface ForumThreadEnrichedHierarchy {
    created_at: string;
    created_by_id: number;
    forum_category_id: number;
    forum_category_name: string;
    forum_sub_category_id: number;
    forum_sub_category_name: string;
    id: number;
    is_subscribed: boolean;
    locked: boolean;
    name: string;
    pinned: boolean;
    posts_amount: number;
    views_count: number;
    poll?: ForumPollHierarchy | null;
}

export interface ForumThreadHierarchy {
    created_at: string;
    created_by: UserLite;
    ever_opened: boolean;
    has_new_posts: boolean;
    id: number;
    latest_post: ForumThreadPostLite;
    locked: boolean;
    name: string;
    pinned: boolean;
    posts_amount: number;
    views_count: number;
}

export interface ForumThreadPostLite {
    created_at: string;
    created_by: UserLite;
    id: number;
    name: string;
    thread_id: number;
}

/** The value threads within a forum sub-category are sorted by. Defaults to `LatestPost`
and is changeable by users with the edit forum sub-category permission. */
export type ForumThreadSortBy = 'latest_post' | 'created_at' | 'name' | 'posts_amount' | 'views_count';

/** The direction `thread_sort_by` is applied in. Defaults to `Descending` and is changeable
by users with the edit forum sub-category permission. */
export type ForumThreadSortDirection = 'ascending' | 'descending';

export interface ForumThreadSubscription {
    forum_sub_category_id: number;
    id: number;
    name: string;
    subscribed_at: string;
}

export interface FreeleechTokenDiscountTier {
    discount_percent: number;
    threshold: number;
}

export interface FreeleechTokensPriceCalculation {
    base_price: number;
    discount_percent: number;
    final_price: number;
    quantity: number;
}

/** A password reset link generated by a staff member for another user. The token it contains
allows its bearer to set a new password without being authenticated. */
export interface GeneratedPasswordResetToken {
    expires_at: string;
    reset_url: string;
}

export interface GetAPIKeys200Response {
    data: Array<APIKey>;
    side_effects: Array<SideEffect>;
}

export interface GetAdventCalendarDoorStats200Response {
    data: AdventCalendarDoorStats;
    side_effects: Array<SideEffect>;
}

export interface GetAllUserClasses200Response {
    data: Array<UserClass>;
    side_effects: Array<SideEffect>;
}

export interface GetArcadiaSettings200Response {
    data: ArcadiaSettings;
    side_effects: Array<SideEffect>;
}

export interface GetArtist200Response {
    data: ArtistEnriched;
    side_effects: Array<SideEffect>;
}

export interface GetArtistTitleGroupsSubscriptions200Response {
    data: PaginatedResultsArtistSubscription;
    side_effects: Array<SideEffect>;
}

export interface GetCSSSheets200Response {
    data: CssSheetsEnriched;
    side_effects: Array<SideEffect>;
}

export interface GetCollage200Response {
    data: CollageEnriched;
    side_effects: Array<SideEffect>;
}

export interface GetCollageSubscriptions200Response {
    data: PaginatedResultsCollageSubscription;
    side_effects: Array<SideEffect>;
}

export interface GetConversation200Response {
    data: ConversationHierarchy;
    side_effects: Array<SideEffect>;
}

export interface GetEmojis200Response {
    data: Array<Emoji>;
    side_effects: Array<SideEffect>;
}

export interface GetEmojisUsage200Response {
    data: Array<EmojiUsage>;
    side_effects: Array<SideEffect>;
}

export interface GetEmptyTitleGroups200Response {
    data: EmptyTitleGroupsResponse;
    side_effects: Array<SideEffect>;
}

export interface GetExternalSourceData200Response {
    data: ExternalDBData;
    side_effects: Array<SideEffect>;
}

export interface GetForum200Response {
    data: ForumOverview;
    side_effects: Array<SideEffect>;
}

export interface GetForumCategory200Response {
    data: ForumCategoryEnriched;
    side_effects: Array<SideEffect>;
}

export interface GetForumPostReactionUsers200Response {
    data: Array<ForumPostReactionUsers>;
    side_effects: Array<SideEffect>;
}

export interface GetForumStats200Response {
    data: ForumStatsResponse;
    side_effects: Array<SideEffect>;
}

export interface GetForumSubCategoryAllowedPosters200Response {
    data: Array<UserLiteAvatar>;
    side_effects: Array<SideEffect>;
}

export interface GetForumSubCategoryAllowedPostersQuery {
    forum_sub_category_id: number;
}

export interface GetForumSubCategoryThreads200Response {
    data: ForumSubCategoryHierarchy;
    side_effects: Array<SideEffect>;
}

export interface GetForumSubCategoryThreadsSubscriptions200Response {
    data: PaginatedResultsForumSubCategorySubscription;
    side_effects: Array<SideEffect>;
}

export interface GetForumThread200Response {
    data: ForumThreadEnrichedHierarchy;
    side_effects: Array<SideEffect>;
}

export interface GetForumThreadPosts200Response {
    data: PaginatedResultsForumPostHierarchy;
    side_effects: Array<SideEffect>;
}

export interface GetForumThreadPostsQuery {
    page?: number | null;
    page_size: number;
    post_id?: number | null;
    thread_id: number;
}

export interface GetForumThreadPostsSubscriptions200Response {
    data: PaginatedResultsForumThreadSubscription;
    side_effects: Array<SideEffect>;
}

export interface GetHomeData200Response {
    data: HomePage;
    side_effects: Array<SideEffect>;
}

export interface GetMe200Response {
    data: Profile;
    side_effects: Array<SideEffect>;
}

export interface GetNotificationCounts200Response {
    data: NotificationCounts;
    side_effects: Array<SideEffect>;
}

export interface GetNotifications200Response {
    data: Notifications;
    side_effects: Array<SideEffect>;
}

export interface GetPublicArcadiaSettings200Response {
    data: PublicArcadiaSettings;
    side_effects: Array<SideEffect>;
}

export interface GetPublishedAdventCalendar200Response {
    data: PublishedAdventCalendar;
    side_effects: Array<SideEffect>;
}

export interface GetSeries200Response {
    data: SeriesEnriched;
    side_effects: Array<SideEffect>;
}

export interface GetShopPricing200Response {
    data: ShopPricing;
    side_effects: Array<SideEffect>;
}

export interface GetStaffPM200Response {
    data: StaffPmHierarchy;
    side_effects: Array<SideEffect>;
}

export interface GetTitleGroup200Response {
    data: TitleGroupAndAssociatedData;
    side_effects: Array<SideEffect>;
}

export interface GetTitleGroupBookmark200Response {
    data: TitleGroupBookmark;
    side_effects: Array<SideEffect>;
}

export interface GetTitleGroupCommentsSubscriptions200Response {
    data: PaginatedResultsTitleGroupSubscription;
    side_effects: Array<SideEffect>;
}

export interface GetTopArtists200Response {
    data: Array<TopArtist>;
    side_effects: Array<SideEffect>;
}

export interface GetTopTitleGroups200Response {
    data: Array<TopTitleGroup>;
    side_effects: Array<SideEffect>;
}

export interface GetTorrentActivities200Response {
    data: PaginatedResultsTorrentActivityAndUser;
    side_effects: Array<SideEffect>;
}

export interface GetTorrentActivitiesOverview200Response {
    data: TorrentActivitiesOverview;
    side_effects: Array<SideEffect>;
}

export interface GetTorrentPeers200Response {
    data: Array<PublicPeer>;
    side_effects: Array<SideEffect>;
}

export interface GetTorrentRequest200Response {
    data: TorrentRequestAndAssociatedData;
    side_effects: Array<SideEffect>;
}

export interface GetTorrentStats200Response {
    data: TorrentStatsResponse;
    side_effects: Array<SideEffect>;
}

export interface GetTorrentTitleGroupId200Response {
    data: TorrentTitleGroupId;
    side_effects: Array<SideEffect>;
}

export interface GetUploadInformation200Response {
    data: UploadInformation;
    side_effects: Array<SideEffect>;
}

export interface GetUser200Response {
    data: PublicProfile;
    side_effects: Array<SideEffect>;
}

export interface GetUserApplications200Response {
    data: PaginatedResultsUserApplicationHierarchy;
    side_effects: Array<SideEffect>;
}

export interface GetUserApplicationsQuery {
    page?: number | null;
    page_size?: number | null;
    status?: UserApplicationStatus | null;
}

export interface GetUserPermissions200Response {
    data: Array<UserPermission>;
    side_effects: Array<SideEffect>;
}

export interface GetUserRegistrationIp200Response {
    data: UserRegistrationIp;
    side_effects: Array<SideEffect>;
}

export interface GetUserSettings200Response {
    data: UserSettingsResponse;
    side_effects: Array<SideEffect>;
}

export interface GetUserStaffNotes200Response {
    data: Array<UserStaffNoteWithAuthor>;
    side_effects: Array<SideEffect>;
}

export interface GetUserStats200Response {
    data: UserStatsResponse;
    side_effects: Array<SideEffect>;
}

export interface GetUserTorrentActivities200Response {
    data: PaginatedResultsTorrentActivityAndTitleGroup;
    side_effects: Array<SideEffect>;
}

export interface GetWikiArticle200Response {
    data: WikiArticleHierarchy;
    side_effects: Array<SideEffect>;
}

export interface Gift {
    bonus_points: number;
    freeleech_tokens: number;
    id: number;
    message: string;
    receiver_id: number;
    sender_id: number;
    sent_at: string;
}

/** User information displayed as a list, that a user can hide with their paranoia settings.
Each variant matches the [`DisplayableUserStats`] variant counting the same information:
a list is hidden as soon as its count is hidden. */
export type HideableUserList = 'torrents' | 'snatched' | 'forum_posts' | 'title_group_comments' | 'request_comments' | 'title_group_ratings';

export interface HomePage {
    latest_posts_in_threads: Array<ForumSearchResult>;
    latest_title_group_comments: Array<TitleGroupCommentSearchResult>;
    latest_title_group_ratings: Array<TitleGroupRatingWithTitleGroup>;
    latest_uploads: Array<TitleGroupHierarchyLite>;
    recent_announcements: Array<ForumPostAndThreadName>;
    site_highlights: Array<SiteHighlightForHome>;
    stats: HomeStats;
}

export interface HomeStats {
    artists: number;
    collages: number;
    enabled_users: number;
    forum_posts: number;
    forum_threads: number;
    leechers: number;
    peers: number;
    seeders: number;
    series: number;
    snatches: number;
    title_group_comments: number;
    title_group_ratings: number;
    titles: number;
    torrent_request_comments: number;
    torrent_requests: number;
    torrent_requests_filled: number;
    torrents: number;
    users_active_this_month: number;
    users_active_this_week: number;
    users_active_today: number;
}

export type HttpMethod = 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE';

export interface IRCAuthCallback200Response {
    data: IrcAuthResponse;
    side_effects: Array<SideEffect>;
}

export interface InsertsEntriesIntoACollage201Response {
    data: Array<TitleGroupCollage>;
    side_effects: Array<SideEffect>;
}

export interface Invitation {
    created_at: string;
    expires_at: string;
    id: number;
    invitation_key: string;
    inviter_notes?: string | null;
    message: string;
    receiver_email: string;
    receiver_id?: number | null;
    sender_id: number;
    user_application_id?: number | null;
}

export interface InvitationHierarchy {
    created_at: string;
    expires_at: string;
    id: number;
    invitation_key: string;
    inviter_notes?: string | null;
    message: string;
    receiver?: UserLiteAvatar | null;
    receiver_email: string;
    sender?: UserLiteAvatar | null;
    sender_id: number;
    user_application_id?: number | null;
}

export type InvitationSearchOrderByColumn = 'created_at' | 'receiver_username' | 'receiver_email' | 'inviter_username' | 'inviter_notes' | 'expires_at';

/** the invitation through which a user joined, as shown on their profile */
export interface InviteInfo {
    created_at: string;
    expires_at: string;
    id: number;
    inviter_notes?: string | null;
    message: string;
    receiver_email: string;
    sender: UserLite;
    user_application?: UserApplication | null;
}

export interface IpCheck {
    /** Name of the provider in the configuration. */
    provider: string;
    result: IpCheckResult;
}

/** What a provider tells about an ip address. Each field is `None` when the provider does not
report it. */
export interface IpCheckResult {
    /** e.g. `AS15169` */
    asn?: string | null;
    city?: string | null;
    country?: string | null;
    /** ISO 3166-1 alpha-2 */
    country_code?: string | null;
    /** The address belongs to a datacenter or a hosting company. */
    is_hosting?: boolean | null;
    is_proxy?: boolean | null;
    is_tor?: boolean | null;
    is_vpn?: boolean | null;
    latitude?: number | null;
    longitude?: number | null;
    organization?: string | null;
    region?: string | null;
}

export interface IrcAccountResponse {
    irc_password: string;
}

export interface IrcAuthRequest {
    accountName: string;
    passphrase: string;
}

export interface IrcAuthResponse {
    success: boolean;
}

export type Language = 'Albanian' | 'Arabic' | 'Belarusian' | 'Bengali' | 'Bosnian' | 'Bulgarian' | 'Cantonese' | 'Catalan' | 'Chinese' | 'Chinese Simplified' | 'Chinese Traditional' | 'Croatian' | 'Czech' | 'Danish' | 'Dutch' | 'English' | 'Estonian' | 'Finnish' | 'French' | 'German' | 'Greek' | 'Hebrew' | 'Hindi' | 'Hungarian' | 'Icelandic' | 'Indonesian' | 'Italian' | 'Japanese' | 'Kannada' | 'Korean' | 'Latvian' | 'Lithuanian' | 'Macedonian' | 'Malay' | 'Malayalam' | 'Mandarin' | 'Nepali' | 'Norwegian' | 'Persian' | 'Polish' | 'Portuguese' | 'Romanian' | 'Russian' | 'Serbian' | 'Slovak' | 'Slovenian' | 'Spanish' | 'Swedish' | 'Tamil' | 'Tagalog' | 'Telugu' | 'Thai' | 'Turkish' | 'Ukrainian' | 'Vietnamese' | 'Wolof' | 'Other';

export interface LinkTitleGroupsInMasterGroupRequest {
    other_title_group_id: number;
    title_group_id: number;
}

export interface ListAdventCalendars200Response {
    data: Array<AdventCalendarLite>;
    side_effects: Array<SideEffect>;
}

export interface ListSiteHighlights200Response {
    data: Array<SiteHighlight>;
    side_effects: Array<SideEffect>;
}

export interface ListStaffPMs200Response {
    data: Array<StaffPmOverview>;
    side_effects: Array<SideEffect>;
}

export interface ListUserBadgeCategories200Response {
    data: Array<UserBadgeCategory>;
    side_effects: Array<SideEffect>;
}

export interface ListUserBadges200Response {
    data: Array<UserBadgeListItem>;
    side_effects: Array<SideEffect>;
}

export interface ListUserEarnedBadges200Response {
    data: UserEarnedBadges;
    side_effects: Array<SideEffect>;
}

export type LogChecksum = 'valid' | 'invalid' | 'missing';

/** A deduction of a rip log score, `points` being the amount removed */
export interface LogDeduction {
    points: number;
    reason: string;
}

export interface Login {
    password: string;
    remember_me: boolean;
    /** Required when the user enabled two factor authentication, ignored otherwise */
    two_factor_authentication?: TwoFactorAuthenticationCode | null;
    username: string;
}

export interface Login200Response {
    data: LoginResponse;
    side_effects: Array<SideEffect>;
}

export interface LoginResponse {
    refresh_token: string;
    token: string;
}

export interface MarkTorrentDeletionsAsReadForm {
    torrent_ids: Array<number>;
}

/** A gift to send to every user matching the search filter. The amounts are what each of them
receives. */
export interface MassGiftRequest {
    hide_banned: boolean;
    permissions?: Array<UserPermission> | null;
    permissions_match?: UserPermissionMatchMode | null;
    registered_after?: string | null;
    registered_before?: string | null;
    username?: string | null;
    bonus_points: number;
    freeleech_tokens: number;
    message: string;
}

export interface MassGiftResult {
    gifts_sent: number;
}

/** A private message to send to every user matching the search filter. */
export interface MassMessageRequest {
    hide_banned: boolean;
    permissions?: Array<UserPermission> | null;
    permissions_match?: UserPermissionMatchMode | null;
    registered_after?: string | null;
    registered_before?: string | null;
    username?: string | null;
    message: string;
    subject: string;
}

export interface MassMessageResult {
    messages_sent: number;
}

export interface MasterGroup {
    created_at: string;
    created_by_id: number;
    /** the links shared by all the title groups of the master group */
    external_links: Array<string>;
    id: number;
    name?: string | null;
    updated_at: string;
}

export interface MasterGroupEntry {
    content_type: ContentType;
    id: number;
    name: string;
    platform?: Platform | null;
}

export interface MergeTitleGroupTagsRequest {
    /** the tag that is merged away: its title groups and its names go to the
target tag, and it ends up soft deleted */
    source_tag_id: number;
    target_tag_id: number;
}

export interface MergeTitleGroupsQuery {
    source_title_group_id: number;
    target_title_group_id: number;
}

export interface MoveTorrentToEditionGroup {
    target_edition_group_id: number;
    torrent_id: number;
}

export interface NotificationAnnounceError {
    error_code: AnnounceErrorCode;
    first_seen_at: string;
    /** hex encoded */
    info_hash: string;
    last_seen_at: string;
    occurrences: number;
    title_group_id?: number | null;
    title_group_name?: string | null;
    /** None when the info_hash is not known by the tracker */
    torrent_id?: number | null;
}

export interface NotificationArtistTitleGroup {
    artist_id: number;
    artist_name: string;
    created_at: string;
    id: number;
    read_status: boolean;
    title_group_id: number;
    title_group_name: string;
}

export interface NotificationCollage {
    collage_id: number;
    collage_name: string;
    created_at: string;
    id: number;
    read_status: boolean;
    title_group_id: number;
    title_group_name: string;
}

export interface NotificationCounts {
    announce_errors: number;
    announcements: number;
    artist_title_groups: number;
    collages: number;
    conversations: number;
    forum_sub_category_threads: number;
    forum_thread_posts: number;
    hit_and_runs: number;
    mentions: number;
    reseed_requests: number;
    staff_pm_messages: number;
    title_group_comments: number;
    title_group_torrents: number;
    torrent_deletions: number;
    torrent_request_comments: number;
}

export interface NotificationForumSubCategoryThread {
    created_at: string;
    forum_sub_category_id: number;
    forum_sub_category_name: string;
    forum_thread_id: number;
    forum_thread_name: string;
    id: number;
    read_status: boolean;
}

export interface NotificationForumThreadPost {
    created_at: string;
    forum_post_id: number;
    forum_thread_id: number;
    forum_thread_name: string;
    id: number;
    read_status: boolean;
}

export interface NotificationHitAndRun {
    /** when it was confirmed, or will be if the torrent is not seeded again until then */
    confirmation_at: string;
    /** false when it is still pending */
    confirmed: boolean;
    created_at: string;
    /** in seconds */
    missing_seed_time: number;
    read_status: boolean;
    title_group_id: number;
    title_group_name: string;
    torrent_id: number;
}

/** The notification tabs whose notifications can all be marked as read at once */
export type NotificationKind = 'mentions' | 'forum_sub_category_threads' | 'forum_thread_posts' | 'title_group_comments' | 'title_group_torrents' | 'reseed_requests' | 'artist_title_groups' | 'collages' | 'torrent_request_comments' | 'torrent_deletions' | 'hit_and_runs';

/** An @username in a forum post or a comment */
export interface NotificationMention {
    created_at: string;
    /** exactly one of the forum post, title group comment and torrent request comment is set,
along with its parent's id */
    forum_post_id?: number | null;
    forum_thread_id?: number | null;
    id: number;
    mentioned_by: UserLite;
    /** the forum thread's name, or the title group's name for comments */
    parent_name: string;
    read_status: boolean;
    title_group_comment_id?: number | null;
    title_group_id?: number | null;
    torrent_request_comment_id?: number | null;
    torrent_request_id?: number | null;
}

export interface NotificationReseedRequest {
    created_at: string;
    /** True once the recipient has marked every request for this torrent as read. */
    read_status: boolean;
    /** Every user who has requested a reseed for this torrent (one line per torrent). */
    requested_by: Array<UserLite>;
    title_group_id: number;
    title_group_name: string;
    torrent_id: number;
}

export interface NotificationStaffPmMessage {
    created_at: string;
    id: number;
    read_status: boolean;
    staff_pm_id: number;
    staff_pm_message_id: number;
    staff_pm_subject: string;
}

export interface NotificationTitleGroupComment {
    created_at: string;
    id: number;
    read_status: boolean;
    /** exactly one of the comment and the rating is set */
    title_group_comment_id?: number | null;
    title_group_id: number;
    title_group_name: string;
    title_group_rating_id?: number | null;
}

export interface NotificationTitleGroupTorrent {
    created_at: string;
    id: number;
    read_status: boolean;
    title_group_id: number;
    title_group_name: string;
    torrent_id: number;
}

export interface NotificationTorrentDeletion {
    deleted_at: string;
    deletion_reason: TorrentDeletionReason;
    extra_information?: string | null;
    read_status: boolean;
    replacement_torrent_id?: number | null;
    title_group_name: string;
    torrent_id: number;
}

export interface NotificationTorrentRequestComment {
    created_at: string;
    id: number;
    read_status: boolean;
    title_group_name: string;
    torrent_request_comment_id: number;
    torrent_request_id: number;
}

export interface Notifications {
    announce_errors: Array<NotificationAnnounceError>;
    artist_title_groups: Array<NotificationArtistTitleGroup>;
    collages: Array<NotificationCollage>;
    forum_sub_category_threads: Array<NotificationForumSubCategoryThread>;
    forum_thread_posts: Array<NotificationForumThreadPost>;
    hit_and_runs: Array<NotificationHitAndRun>;
    mentions: Array<NotificationMention>;
    reseed_requests: Array<NotificationReseedRequest>;
    staff_pm_messages: Array<NotificationStaffPmMessage>;
    title_group_comments: Array<NotificationTitleGroupComment>;
    title_group_torrents: Array<NotificationTitleGroupTorrent>;
    torrent_deletions: Array<NotificationTorrentDeletion>;
    torrent_request_comments: Array<NotificationTorrentRequestComment>;
}

export interface OAuthAuthorize {
    /** Query string of the authorization request, as the frontend authorize page received it. */
    authorization_query: string;
}

export interface OAuthAuthorize200Response {
    data: OAuthAuthorizeResponse;
    side_effects: Array<SideEffect>;
}

export interface OAuthAuthorizeResponse {
    /** Where to send the browser: the client's redirect URI with a code, or with an error. */
    redirect_url: string;
}

/** An OAuth2 error answer, shaped as `{error}`. */
export interface OAuthErrorResponse {
    error: string;
}

export interface OpenAdventCalendarDoor200Response {
    data: AdventCalendarDoorOpeningResult;
    side_effects: Array<SideEffect>;
}

export type OrderByDirection = 'asc' | 'desc';

export interface PaginatedResultsAdventCalendarDoorOpener {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsAdventCalendarDoorOpenerResultsInner>;
    total_items: number;
}

export interface PaginatedResultsAdventCalendarDoorOpenerResultsInner {
    bonus_points: number;
    download_removed: number;
    freeleech_tokens: number;
    invitations: number;
    opened_at: string;
    upload: number;
    user: UserLiteAvatar;
}

export interface PaginatedResultsArtistSearchResult {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsArtistSearchResultResultsInner>;
    total_items: number;
}

export interface PaginatedResultsArtistSearchResultResultsInner {
    aliases: Array<string>;
    created_at: string;
    created_by_id: number;
    id: number;
    name: string;
    pictures: Array<string>;
    title_groups_amount: number;
}

export interface PaginatedResultsArtistSubscription {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsArtistSubscriptionResultsInner>;
    total_items: number;
}

export interface PaginatedResultsArtistSubscriptionResultsInner {
    aliases: Array<string>;
    id: number;
    name: string;
    pictures: Array<string>;
    subscribed_at: string;
}

export interface PaginatedResultsBonusPointsLog {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsBonusPointsLogResultsInner>;
    total_items: number;
}

export interface PaginatedResultsBonusPointsLogResultsInner {
    action: BonusPointsLogAction;
    amount: number;
    created_at: string;
    details?: string | null;
    item_id?: number | null;
    user_id: number;
}

export interface PaginatedResultsCollageSearchResult {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsCollageSearchResultResultsInner>;
    total_items: number;
}

export interface PaginatedResultsCollageSearchResultResultsInner {
    category: CollageCategory;
    cover?: string | null;
    created_at: string;
    created_by: UserLite;
    created_by_id: number;
    description: string;
    entries_amount: number;
    id: number;
    last_entry_at: string;
    name: string;
    tags: Array<string>;
}

export interface PaginatedResultsCollageSubscription {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsCollageSubscriptionResultsInner>;
    total_items: number;
}

export interface PaginatedResultsCollageSubscriptionResultsInner {
    cover?: string | null;
    id: number;
    name: string;
    subscribed_at: string;
}

export interface PaginatedResultsConversationSearchResult {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsConversationSearchResultResultsInner>;
    total_items: number;
}

export interface PaginatedResultsConversationSearchResultResultsInner {
    conversation_created_at: string;
    conversation_id: number;
    correspondent_banned: boolean;
    correspondent_id: number;
    correspondent_username: string;
    correspondent_warned: boolean;
    last_message_created_at: string;
    last_message_created_by_id: number;
    last_message_created_by_username: string;
    locked: boolean;
    messages_amount: number;
    receiver_banned: boolean;
    receiver_id: number;
    receiver_last_seen_at?: string | null;
    receiver_username: string;
    receiver_warned: boolean;
    sender_banned: boolean;
    sender_id: number;
    sender_last_seen_at: string;
    sender_username: string;
    sender_warned: boolean;
    subject: string;
}

export interface PaginatedResultsForumPostHierarchy {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsForumPostHierarchyResultsInner>;
    total_items: number;
}

export interface PaginatedResultsForumPostHierarchyResultsInner {
    content: string;
    created_at: string;
    created_by: UserLiteAvatar;
    forum_thread_id: number;
    id: number;
    locked: boolean;
    /** Only filled when reading the posts of a thread; empty everywhere else. */
    reactions: Array<ContentReaction>;
    sticky: boolean;
    updated_at: string;
}

export interface PaginatedResultsForumPostWithLocation {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsForumPostWithLocationResultsInner>;
    total_items: number;
}

/** A forum post displayed outside of its thread: it carries the thread, sub category and
category it was written in. */
export interface PaginatedResultsForumPostWithLocationResultsInner {
    content: string;
    created_at: string;
    created_by: UserLiteAvatar;
    forum_thread_id: number;
    id: number;
    locked: boolean;
    /** Only filled when reading the posts of a thread; empty everywhere else. */
    reactions: Array<ContentReaction>;
    sticky: boolean;
    updated_at: string;
    category_id: number;
    category_name: string;
    sub_category_id: number;
    sub_category_name: string;
    thread_name: string;
}

export interface PaginatedResultsForumSearchResult {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsForumSearchResultResultsInner>;
    total_items: number;
}

export interface PaginatedResultsForumSearchResultResultsInner {
    category_id: number;
    category_name: string;
    post: string;
    post_created_at: string;
    post_created_by_id: number;
    post_created_by_username: string;
    post_id: number;
    sub_category_id: number;
    sub_category_name: string;
    thread_id: number;
    thread_name: string;
}

export interface PaginatedResultsForumSubCategorySubscription {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsForumSubCategorySubscriptionResultsInner>;
    total_items: number;
}

export interface PaginatedResultsForumSubCategorySubscriptionResultsInner {
    id: number;
    name: string;
    subscribed_at: string;
}

export interface PaginatedResultsForumThreadSubscription {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsForumThreadSubscriptionResultsInner>;
    total_items: number;
}

export interface PaginatedResultsForumThreadSubscriptionResultsInner {
    forum_sub_category_id: number;
    id: number;
    name: string;
    subscribed_at: string;
}

export interface PaginatedResultsInvitationHierarchy {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsInvitationHierarchyResultsInner>;
    total_items: number;
}

export interface PaginatedResultsInvitationHierarchyResultsInner {
    created_at: string;
    expires_at: string;
    id: number;
    invitation_key: string;
    inviter_notes?: string | null;
    message: string;
    receiver?: UserLiteAvatar | null;
    receiver_email: string;
    sender?: UserLiteAvatar | null;
    sender_id: number;
    user_application_id?: number | null;
}

export interface PaginatedResultsTitleGroupAppliedTag {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsTitleGroupAppliedTagResultsInner>;
    total_items: number;
}

export interface PaginatedResultsTitleGroupAppliedTagResultsInner {
    created_at: string;
    created_by: UserLite;
    tag_id: number;
    tag_name: string;
    /** `tags` holds every tag applied to the title group, `edition_groups` is always empty */
    title_group: TitleGroupHierarchyLite;
    /** amount of tags applied by `created_by` on any title group, within the requested time range */
    user_applied_tags_amount: number;
}

export interface PaginatedResultsTitleGroupCommentSearchResult {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsTitleGroupCommentSearchResultResultsInner>;
    total_items: number;
}

export interface PaginatedResultsTitleGroupCommentSearchResultResultsInner {
    content: string;
    created_at: string;
    created_by: UserLite;
    id: number;
    title_group_id: number;
    title_group_name: string;
}

export interface PaginatedResultsTitleGroupCommentWithLocation {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsTitleGroupCommentWithLocationResultsInner>;
    total_items: number;
}

/** A title group comment displayed outside of its title group: it carries the title group it
was written on. */
export interface PaginatedResultsTitleGroupCommentWithLocationResultsInner {
    answers_to_comment_id?: number | null;
    /** the rating the author gave to the title group, if they rated it */
    author_rating?: number | null;
    content: string;
    created_at: string;
    created_by: UserLiteAvatar;
    created_by_id: number;
    id: number;
    locked: boolean;
    refers_to_torrent_id?: number | null;
    title_group_id: number;
    updated_at: string;
    title_group_name: string;
}

export interface PaginatedResultsTitleGroupHierarchyLite {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsTitleGroupHierarchyLiteResultsInner>;
    total_items: number;
}

export interface PaginatedResultsTitleGroupHierarchyLiteResultsInner {
    affiliated_artists: Array<AffiliatedArtistLite>;
    category?: TitleGroupCategory | null;
    content_type: ContentType;
    covers: Array<string>;
    edition_groups: Array<EditionGroupHierarchyLite>;
    id: number;
    name: string;
    original_release_date: string | null;
    original_release_date_only_year_known: boolean;
    platform?: Platform | null;
    /** the collected ratings of the title group on external websites */
    public_ratings: Array<PublicRating>;
    series?: SeriesLite | null;
    tags: Array<string>;
    user_rating_average?: number | null;
    user_rating_count: number;
}

export interface PaginatedResultsTitleGroupRatingHierarchy {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsTitleGroupRatingHierarchyResultsInner>;
    total_items: number;
}

export interface PaginatedResultsTitleGroupRatingHierarchyResultsInner {
    comment?: string | null;
    created_at: string;
    created_by: UserLiteAvatar;
    id: number;
    rating: number;
    updated_at: string;
}

export interface PaginatedResultsTitleGroupRatingWithTitleGroup {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsTitleGroupRatingWithTitleGroupResultsInner>;
    total_items: number;
}

/** A rating displayed outside of its title group. */
export interface PaginatedResultsTitleGroupRatingWithTitleGroupResultsInner {
    comment?: string | null;
    created_at: string;
    created_by: UserLite;
    id: number;
    rating: number;
    title_group: TitleGroupHierarchyLite;
    updated_at: string;
}

export interface PaginatedResultsTitleGroupSubscription {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsTitleGroupSubscriptionResultsInner>;
    total_items: number;
}

export interface PaginatedResultsTitleGroupSubscriptionResultsInner {
    affiliated_artists: Array<AffiliatedArtistLite>;
    category?: TitleGroupCategory | null;
    content_type: ContentType;
    covers: Array<string>;
    edition_groups: Array<EditionGroupHierarchyLite>;
    id: number;
    name: string;
    original_release_date: string | null;
    original_release_date_only_year_known: boolean;
    platform?: Platform | null;
    /** the collected ratings of the title group on external websites */
    public_ratings: Array<PublicRating>;
    series?: SeriesLite | null;
    tags: Array<string>;
    user_rating_average?: number | null;
    user_rating_count: number;
    subscribed_at: string;
}

export interface PaginatedResultsTitleGroupTagEnriched {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsTitleGroupTagEnrichedResultsInner>;
    total_items: number;
}

export interface PaginatedResultsTitleGroupTagEnrichedResultsInner {
    created_at: string;
    created_by: UserLite;
    deleted_at?: string | null;
    deleted_by?: UserLite | null;
    deletion_reason?: string | null;
    id: number;
    name: string;
    synonyms: Array<string>;
    uses: number;
}

export interface PaginatedResultsTitleGroupTagLite {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsTitleGroupTagLiteResultsInner>;
    total_items: number;
}

export interface PaginatedResultsTitleGroupTagLiteResultsInner {
    id: number;
    name: string;
    synonyms: Array<string>;
}

export interface PaginatedResultsTorrentActivityAndTitleGroup {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsTorrentActivityAndTitleGroupResultsInner>;
    total_items: number;
}

export interface PaginatedResultsTorrentActivityAndTitleGroupResultsInner {
    title_group: TitleGroupHierarchyLite;
    torrent_activity: TorrentActivity;
}

export interface PaginatedResultsTorrentActivityAndUser {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsTorrentActivityAndUserResultsInner>;
    total_items: number;
}

export interface PaginatedResultsTorrentActivityAndUserResultsInner {
    bonus_points: number;
    completed_at?: string | null;
    downloaded: number;
    first_seen_seeding_at?: string | null;
    grabbed_at?: string | null;
    last_seen_seeding_at?: string | null;
    real_downloaded: number;
    real_uploaded: number;
    seeder: boolean;
    total_seed_time: number;
    uploaded: number;
    user: UserLite;
}

export interface PaginatedResultsTorrentRequestCommentWithLocation {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsTorrentRequestCommentWithLocationResultsInner>;
    total_items: number;
}

/** A torrent request comment displayed outside of its torrent request: it carries the title
group the request was made for. */
export interface PaginatedResultsTorrentRequestCommentWithLocationResultsInner {
    content: string;
    created_at: string;
    created_by: UserLiteAvatar;
    created_by_id: number;
    id: number;
    torrent_request_id: number;
    updated_at: string;
    title_group_id: number;
    title_group_name: string;
}

export interface PaginatedResultsTorrentRequestWithTitleGroupLite {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsTorrentRequestWithTitleGroupLiteResultsInner>;
    total_items: number;
}

export interface PaginatedResultsTorrentRequestWithTitleGroupLiteResultsInner {
    affiliated_artists: Array<AffiliatedArtistLite>;
    series?: SeriesLite | null;
    /** when the user subscribed to the request's comments, only set when listing their subscriptions */
    subscribed_at?: string | null;
    title_group: TitleGroupLite;
    torrent_request: TorrentRequestHierarchyLite;
}

export interface PaginatedResultsUnauthorizedAccess {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsUnauthorizedAccessResultsInner>;
    total_items: number;
}

export interface PaginatedResultsUnauthorizedAccessResultsInner {
    created_at: string;
    id: number;
    missing_permission: UserPermission;
    path: string;
    user: UserLiteAvatar;
}

export interface PaginatedResultsUserApplicationHierarchy {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsUserApplicationHierarchyResultsInner>;
    total_items: number;
}

export interface PaginatedResultsUserApplicationHierarchyResultsInner {
    applied_from_ip: string;
    body: string;
    created_at: string;
    email: string;
    id: number;
    referral: string;
    staff_note: string;
    status: UserApplicationStatus;
    user?: UserLite | null;
}

export interface PaginatedResultsUserEditChangeLogResult {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsUserEditChangeLogResultResultsInner>;
    total_items: number;
}

export interface PaginatedResultsUserEditChangeLogResultResultsInner {
    edited_at: string;
    edited_by: UserLiteAvatar;
    edits: { [key: string]: FieldEdit; };
    id: number;
    item_id: number;
    item_type: string;
}

export interface PaginatedResultsUserSearchResult {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsUserSearchResultResultsInner>;
    total_items: number;
}

/** A user as seen in the user search. Like in [`PublicUser`], every statistic that the user can
hide with their paranoia settings is set to `None` when the requesting user may not see it. */
export interface PaginatedResultsUserSearchResultResultsInner {
    avatar?: string | null;
    banned: boolean;
    bonus_points?: number | null;
    class_name: string;
    created_at?: string | null;
    downloaded?: number | null;
    forum_posts?: number | null;
    forum_threads?: number | null;
    id: number;
    last_seen?: string | null;
    paranoia_hidden_stats: Array<DisplayableUserStats>;
    seeding?: number | null;
    title_group_comments?: number | null;
    title_group_tags_applied: number;
    title_groups?: number | null;
    torrents?: number | null;
    uploaded?: number | null;
    username: string;
    warned: boolean;
}

export interface PaginatedResultsWikiSearchResult {
    page: number;
    page_size: number;
    results: Array<PaginatedResultsWikiSearchResultResultsInner>;
    total_items: number;
}

export interface PaginatedResultsWikiSearchResultResultsInner {
    created_at: string;
    id: number;
    title: string;
    updated_at: string;
}

export type PeerStatus = 'seeding' | 'leeching' | 'snatched' | 'grabbed';

export interface PinForumThread {
    pin: boolean;
    thread_id: number;
}

export type Platform = 'Windows' | 'DOS' | 'Linux' | 'MacOS' | 'IOS' | 'AppleBandaiPippin' | 'AppleII' | 'Android' | 'Xbox' | 'Xbox360' | 'XboxOne' | 'XboxSeriesXS' | 'Playstation' | 'Playstation2' | 'Playstation3' | 'Playstation4' | 'Playstation5' | 'PlaystationPortable' | 'PlaystationVita' | 'GameBoy' | 'GameBoyAdvance' | 'GameBoyColor' | 'NES' | 'SNES' | 'N64' | 'ThreeDS' | 'New3DS' | 'DS' | 'VirtualBoy' | 'GameCube' | 'Wii' | 'WiiU' | 'Switch' | 'Switch2' | 'Dreamcast' | 'GameGear' | 'MasterSystem' | 'MegaDrive' | 'Pico' | 'Saturn' | 'SG1000' | 'Atari2600' | 'Atari5200' | 'Atari7800' | 'AtariJaguar' | 'AtariLynx' | 'AtariST' | 'AmstradCPC' | 'BandaiWonderSwan' | 'BandaiWonderSwanColor' | 'Commodore64' | 'Commodore128' | 'CommodoreAmiga' | 'AmigaCD32' | 'CommodorePlus4' | 'CommodoreVIC20';

export interface Profile {
    earned_badges: Array<UserEarnedBadgeWithDetails>;
    /** the confirmed ones, not set when the hit and runs are disabled */
    hit_and_runs?: number | null;
    last_five_snatched_torrents: Array<TitleGroupHierarchyLite>;
    last_five_uploaded_torrents: Array<TitleGroupHierarchyLite>;
    torrent_clients: Array<TorrentClient>;
    user: User;
    user_warnings: Array<UserWarning>;
}

export interface PromotionPricing {
    cost: number;
    next_class_name: string;
    requirements_met: boolean;
}

export interface PublicArcadiaSettings {
    available_shop_items: Array<AvailableShopItem>;
    bonus_points_alias: string;
    bonus_points_decimal_places: number;
    custom_footer?: string | null;
    custom_js_code?: string | null;
    display_image_host_drag_and_drop: boolean;
    displayable_user_stats: Array<DisplayableUserStats>;
    displayed_top_bar_stats: Array<DisplayedTopBarStats>;
    emails_enabled: boolean;
    global_download_factor: number;
    global_upload_factor: number;
    irc_enabled: boolean;
    irc_webchat_default_channels: Array<string>;
    irc_webchat_enabled: boolean;
    logo_subtitle?: string | null;
    min_amount_tags_title_group: number;
    open_signups: boolean;
    rating_icons: Array<RatingIcon>;
    reseed_requestable_after_hours: number;
    /** set when an advent calendar is published and currently running */
    running_advent_calendar_button_text?: string | null;
    torrent_request_vote_currencies: Array<TorrentRequestVoteCurrency>;
    two_factor_authentication_required: boolean;
    uploads_disabled: boolean;
    uploads_disabled_message?: string | null;
    user_rating_label: string;
}

export interface PublicPeer {
    agent: string;
    downloaded: number;
    ip?: string | null;
    left: number;
    port?: number | null;
    seeder: boolean;
    uploaded: number;
    user: UserLite;
}

export interface PublicProfile {
    earned_badges: Array<UserEarnedBadgeWithDetails>;
    /** the confirmed ones, only sent to the user themselves and to the users who can see foreign
hit and runs, not set when the hit and runs are disabled */
    hit_and_runs?: number | null;
    /** only sent to the users who can see foreign invitations */
    invite_info?: InviteInfo | null;
    last_five_snatched_torrents: Array<TitleGroupHierarchyLite>;
    last_five_uploaded_torrents: Array<TitleGroupHierarchyLite>;
    torrent_clients: Array<TorrentClient>;
    user: PublicUser;
}

/** A title group's rating on an external website, on the scale of that website. */
export interface PublicRating {
    collected_at: string;
    external_link: string;
    /** the average rating, on the scale of the website */
    rating: number;
    votes: number;
}

/** A rating a provider failed to answer with when it was refetched. */
export interface PublicRatingFetchFailure {
    /** the message of the provider, or why it could not be asked */
    error: string;
    external_link: string;
}

/** A user's profile as seen by another user. Every statistic that the user can hide with their
paranoia settings is optional, and is set to `None` when the requesting user is not allowed
to see it. */
export interface PublicUser {
    artist_comments?: number | null;
    avatar?: string | null;
    average_seeding_time?: number | null;
    banned: boolean;
    bonus_points?: number | null;
    class_locked: boolean;
    class_name: string;
    collages_started?: number | null;
    created_at?: string | null;
    custom_title?: string | null;
    description: string;
    downloaded?: number | null;
    edition_groups?: number | null;
    /** only sent to the user themselves and to staff that can edit them */
    email?: string | null;
    forum_posts?: number | null;
    forum_threads?: number | null;
    id: number;
    invitations?: number | null;
    invited?: number | null;
    last_seen?: string | null;
    leeching?: number | null;
    paranoia_hidden_lists: Array<HideableUserList>;
    paranoia_hidden_stats: Array<DisplayableUserStats>;
    real_downloaded?: number | null;
    real_uploaded?: number | null;
    request_comments?: number | null;
    requests_filled?: number | null;
    requests_voted?: number | null;
    seeding?: number | null;
    seeding_size?: number | null;
    snatched?: number | null;
    title_group_comments?: number | null;
    title_group_ratings?: number | null;
    title_groups?: number | null;
    torrents?: number | null;
    uploaded?: number | null;
    username: string;
    warned: boolean;
}

export interface PublishedAdventCalendar {
    doors: Array<AdventCalendarDoorForUser>;
    ends_at: string;
    id: number;
    name: string;
    starts_at: string;
    top_message: string;
}

/** The icon displayed next to the ratings greater than or equal to `minimum_rating`, up to the
next threshold. */
export interface RatingIcon {
    icon_url: string;
    minimum_rating: number;
}

export interface RefetchTitleGroupPublicRatings200Response {
    data: RefetchTitleGroupPublicRatingsResponse;
    side_effects: Array<SideEffect>;
}

export interface RefetchTitleGroupPublicRatingsRequest {
    /** the links of the title group, or of its master group, to refetch the ratings of, the others are ignored */
    external_links: Array<string>;
    title_group_id: number;
}

export interface RefetchTitleGroupPublicRatingsResponse {
    /** the links whose provider failed, their stored rating, if any, is kept */
    failures: Array<PublicRatingFetchFailure>;
    /** every rating of the title group, including the ones refetched successfully */
    public_ratings: Array<PublicRating>;
}

export interface RefreshToken {
    refresh_token: string;
}

export interface Register {
    email: string;
    password: string;
    password_verify: string;
    username: string;
}

export interface Register201Response {
    data: RegisteredUser;
    side_effects: Array<SideEffect>;
}

/** Answered to a registration, without the password hash, passkey and other private columns of
the user. */
export interface RegisteredUser {
    email: string;
    /** whether the user has to follow the link sent to their email before logging in */
    email_confirmation_required: boolean;
    id: number;
    username: string;
}

export interface RehashTorrentsResponse {
    updated_torrents_amount: number;
}

export interface RehashTorrentsWithSourceTag200Response {
    data: RehashTorrentsResponse;
    side_effects: Array<SideEffect>;
}

export interface RelatedForumThread {
    created_at: string;
    forum_thread_id: number;
    thread_name: string;
}

export interface RemoveAffiliatedArtistsForm {
    affiliation_ids: Array<number>;
}

export interface RemoveTitleGroupFromMasterGroupRequest {
    title_group_id: number;
}

export interface RemoveTitleGroupFromSeriesRequest {
    series_id: number;
    title_group_id: number;
}

export interface RemovedTitleGroupTag {
    tag_name: string;
    title_group_id: number;
}

export interface ReorderEmojiEntry {
    id: number;
    sort_order: number;
}

export interface ReorderEmojis {
    emojis: Array<ReorderEmojiEntry>;
}

export interface ReorderForumCategories {
    categories: Array<ReorderForumCategoryEntry>;
}

export interface ReorderForumCategoryEntry {
    id: number;
    sort_order: number;
}

export interface ReorderForumSubCategories {
    forum_category_id: number;
    sub_categories: Array<ReorderForumSubCategoryEntry>;
}

export interface ReorderForumSubCategoryEntry {
    id: number;
    sort_order: number;
}

export interface ReorderUserBadgeEntry {
    id: number;
    sort_order: number;
}

export interface ReorderUserBadges {
    badges: Array<ReorderUserBadgeEntry>;
}

export interface ResetIRCPassword200Response {
    data: IrcAccountResponse;
    side_effects: Array<SideEffect>;
}

export interface ResetPasskey200Response {
    data: ResetPasskeyResponse;
    side_effects: Array<SideEffect>;
}

export interface ResetPasskeyResponse {
    passkey: string;
}

export interface RestoreTitleGroupTagRequest {
    id: number;
}

/** An artist as returned by a scraper, before it has been created in the database. */
export interface ScrapedAffiliatedArtist {
    aliases: Array<string>;
    description: string;
    external_links?: Array<string>;
    name: string;
    nickname?: string | null;
    pictures: Array<string>;
    roles: Array<ArtistRole>;
}

/** The data returned by an external source plugin. Artists are given by name,
arcadia creates them and turns them into affiliated artists. */
export interface ScrapedExternalData {
    affiliated_artists?: Array<ScrapedAffiliatedArtist>;
    edition_group?: UserCreatedEditionGroup | null;
    /** The isbn-10 of a book, converted into the edition group's isbn-13 when the plugin gave none. */
    isbn_10?: string | null;
    /** The rating found on the scraped page, saved before the title group is created so it does
not have to be asked for again. */
    public_rating?: ScrapedPublicRating | null;
    title_group?: UserCreatedTitleGroup | null;
}

/** A rating returned by an external source plugin along with the title. */
export interface ScrapedPublicRating {
    /** one of the title group's `external_links`, as cleaned by the plugin */
    external_link: string;
    rating: number;
    votes: number;
}

export interface SearchArtists200Response {
    data: PaginatedResultsArtistSearchResult;
    side_effects: Array<SideEffect>;
}

export interface SearchArtistsLite200Response {
    data: Array<ArtistLite>;
    side_effects: Array<SideEffect>;
}

export interface SearchArtistsQuery {
    name?: string | null;
    order_by_column: ArtistSearchOrderByColumn;
    order_by_direction: OrderByDirection;
    page: number;
    page_size: number;
}

export interface SearchBonusPointsLogs200Response {
    data: PaginatedResultsBonusPointsLog;
    side_effects: Array<SideEffect>;
}

export interface SearchBonusPointsLogsQuery {
    actions: string;
    from_date: string;
    order_by_column: BonusPointsLogOrderByColumn;
    order_by_direction: OrderByDirection;
    page: number;
    page_size: number;
    to_date: string;
    /** user whose logs are searched.
searching the logs of another user requires the see_foreign_bonus_points_logs permission */
    user_id: number;
}

export interface SearchCollages200Response {
    data: PaginatedResultsCollageSearchResult;
    side_effects: Array<SideEffect>;
}

export interface SearchCollagesLite200Response {
    data: Array<CollageLite>;
    side_effects: Array<SideEffect>;
}

export interface SearchCollagesLiteQuery {
    name: string;
    results_amount: number;
}

export interface SearchCollagesQuery {
    name?: string | null;
    order_by_column: CollageSearchOrderByColumn;
    order_by_direction: OrderByDirection;
    page: number;
    page_size: number;
    tags?: Array<string> | null;
}

export interface SearchConversations200Response {
    data: PaginatedResultsConversationSearchResult;
    side_effects: Array<SideEffect>;
}

export interface SearchDonations200Response {
    data: SearchDonationsResponse;
    side_effects: Array<SideEffect>;
}

export interface SearchDonationsQuery {
    created_by_id?: number | null;
    donated_at_end?: string | null;
    donated_at_start?: string | null;
    donated_by_id?: number | null;
    max_amount?: number | null;
    min_amount?: number | null;
    order_by_column?: DonationOrderBy;
    order_by_direction?: OrderByDirection;
    page: number;
    page_size: number;
}

export interface SearchDonationsResponse {
    page: number;
    page_size: number;
    results: Array<DonationSearchResult>;
    total_amount: number;
    total_items: number;
    unique_donors_count: number;
}

export interface SearchForum200Response {
    data: PaginatedResultsForumSearchResult;
    side_effects: Array<SideEffect>;
}

export interface SearchForumPosts200Response {
    data: PaginatedResultsForumPostWithLocation;
    side_effects: Array<SideEffect>;
}

export interface SearchSentInvitations200Response {
    data: PaginatedResultsInvitationHierarchy;
    side_effects: Array<SideEffect>;
}

export interface SearchSentInvitationsQuery {
    inviter_notes: string;
    order_by_column: InvitationSearchOrderByColumn;
    order_by_direction: OrderByDirection;
    page: number;
    page_size: number;
    receiver_username?: string | null;
    show_foreign_invitations: boolean;
}

export interface SearchSeries200Response {
    data: SeriesSearchResponse;
    side_effects: Array<SideEffect>;
}

export interface SearchSeriesLite200Response {
    data: Array<SeriesLite>;
    side_effects: Array<SideEffect>;
}

export interface SearchSeriesQuery {
    name?: string | null;
    order_by_column: SeriesSearchOrderByColumn;
    order_by_direction: OrderByDirection;
    page: number;
    page_size: number;
}

export interface SearchSubscriptionsQuery {
    order_by_column: SubscriptionOrderByColumn;
    order_by_direction: OrderByDirection;
    page: number;
    page_size: number;
}

export interface SearchTitleGroupAppliedTags200Response {
    data: PaginatedResultsTitleGroupAppliedTag;
    side_effects: Array<SideEffect>;
}

export interface SearchTitleGroupAppliedTagsQuery {
    content_type?: ContentType | null;
    /** when true, only the tags applied by a user who did not create the title group are returned */
    exclude_title_group_creator: boolean;
    order_by_column: TitleGroupAppliedTagOrderByColumn;
    order_by_direction: OrderByDirection;
    page: number;
    page_size: number;
    /** exact name of the tag */
    tag_name?: string | null;
    /** partial name of the title group */
    title_group_name?: string | null;
    /** start of the time range used to compute `user_applied_tags_amount`, does not filter the results */
    user_applied_tags_after?: string | null;
    /** end of the time range used to compute `user_applied_tags_amount`, does not filter the results */
    user_applied_tags_before?: string | null;
    /** partial username of the user who applied the tag */
    username?: string | null;
}

export interface SearchTitleGroupComments200Response {
    data: PaginatedResultsTitleGroupCommentSearchResult;
    side_effects: Array<SideEffect>;
}

export interface SearchTitleGroupInfo200Response {
    data: Array<TitleGroupLite>;
    side_effects: Array<SideEffect>;
}

export interface SearchTitleGroupRatings200Response {
    data: PaginatedResultsTitleGroupRatingHierarchy;
    side_effects: Array<SideEffect>;
}

export interface SearchTitleGroupRatingsSiteWide200Response {
    data: PaginatedResultsTitleGroupRatingWithTitleGroup;
    side_effects: Array<SideEffect>;
}

export interface SearchTitleGroupTags200Response {
    data: PaginatedResultsTitleGroupTagEnriched;
    side_effects: Array<SideEffect>;
}

export interface SearchTitleGroupTagsLite200Response {
    data: PaginatedResultsTitleGroupTagLite;
    side_effects: Array<SideEffect>;
}

export interface SearchTitleGroupTagsLiteQuery {
    name: string;
    page: number;
    page_size: number;
}

export interface SearchTitleGroupTagsQuery {
    name: string;
    order_by_column: TitleGroupTagSearchOrderByColumn;
    order_by_direction: OrderByDirection;
    page: number;
    page_size: number;
    /** when true, the deleted tags are returned alongside the live ones */
    show_deleted: boolean;
}

export interface SearchTorrentRequests200Response {
    data: PaginatedResultsTorrentRequestWithTitleGroupLite;
    side_effects: Array<SideEffect>;
}

export interface SearchTorrentRequestsQuery {
    include_filled: boolean;
    order_by: TorrentRequestSearchOrderBy;
    order_by_direction: OrderByDirection;
    page?: number | null;
    page_size?: number | null;
    tags?: Array<string> | null;
    title_group_name?: string | null;
}

export interface SearchTorrents200Response {
    data: PaginatedResultsTitleGroupHierarchyLite;
    side_effects: Array<SideEffect>;
}

export interface SearchUnauthorizedAccessLogs200Response {
    data: PaginatedResultsUnauthorizedAccess;
    side_effects: Array<SideEffect>;
}

export interface SearchUnauthorizedAccessQuery {
    from_date: string;
    page: number;
    page_size: number;
    permission?: UserPermission | null;
    sort_by_column: UnauthorizedAccessSortByColumn;
    sort_by_direction: OrderByDirection;
    to_date: string;
    user_id?: number | null;
}

export interface SearchUserEditChangeLogs200Response {
    data: PaginatedResultsUserEditChangeLogResult;
    side_effects: Array<SideEffect>;
}

export interface SearchUserEditChangeLogsQuery {
    item_type?: string | null;
    page: number;
    page_size: number;
    sort_by_column: UserEditChangeLogSortByColumn;
    sort_by_direction: OrderByDirection;
    user_id?: number | null;
}

export interface SearchUserTitleGroupComments200Response {
    data: PaginatedResultsTitleGroupCommentWithLocation;
    side_effects: Array<SideEffect>;
}

export interface SearchUserTorrentRequestComments200Response {
    data: PaginatedResultsTorrentRequestCommentWithLocation;
    side_effects: Array<SideEffect>;
}

export interface SearchUsers200Response {
    data: PaginatedResultsUserSearchResult;
    side_effects: Array<SideEffect>;
}

export interface SearchUsersLite200Response {
    data: Array<UserLite>;
    side_effects: Array<SideEffect>;
}

export interface SearchUsersQuery {
    hide_banned: boolean;
    permissions?: Array<UserPermission> | null;
    permissions_match?: UserPermissionMatchMode | null;
    registered_after?: string | null;
    registered_before?: string | null;
    username?: string | null;
    order_by: UserSearchOrderBy;
    order_by_direction: OrderByDirection;
    page: number;
    page_size: number;
}

export interface SearchWikiArticles200Response {
    data: PaginatedResultsWikiSearchResult;
    side_effects: Array<SideEffect>;
}

export type SeedersPerTorrent = 'current' | '1' | '2' | '3' | '4' | '5' | '10' | '15' | '20' | '25' | '50' | '100' | '10_percent' | '25_percent' | '50_percent' | '75_percent' | '100_percent' | '150_percent' | '200_percent' | '300_percent' | '500_percent';

export interface SentInvitation {
    inviter_notes?: string | null;
    message: string;
    receiver_email: string;
    user_application_id?: number | null;
}

export interface Series {
    banners?: Array<string> | null;
    covers: Array<string>;
    created_at: string;
    created_by_id: number;
    description: string;
    id: number;
    name: string;
    updated_at: string;
}

export interface SeriesEnriched {
    related_threads: Array<RelatedForumThread>;
    series: Series;
    tags: { [key: string]: number; };
    title_group_stats: TitleGroupStatsResponse;
}

export interface SeriesLite {
    id: number;
    name: string;
}

export type SeriesSearchOrderByColumn = 'name' | 'title_groups_amount';

export interface SeriesSearchResponse {
    results: Array<SeriesSearchResult>;
    total_items: number;
}

export interface SeriesSearchResult {
    banners?: Array<string> | null;
    covers: Array<string>;
    created_at: string;
    created_by_id: number;
    id: number;
    name: string;
    title_groups_amount: number;
}

export interface SetTorrentStaffChecked {
    staff_checked: boolean;
    torrent_id: number;
}

export interface ShopPricing {
    freeleech_token_base_price?: number | null;
    freeleech_token_discount_tiers?: Array<FreeleechTokenDiscountTier> | null;
    promotion?: PromotionPricing | null;
    upload_base_price_per_gb?: number | null;
    upload_discount_tiers?: Array<UploadDiscountTier> | null;
}

export type SideEffect = SideEffectOneOf | SideEffectOneOf1;

export interface SideEffectOneOf {
    amount: number;
    type: 'bonus_points';
}

/** A text to show to the user. Any handler can send one by inserting it in the extensions of
its response. */
export interface SideEffectOneOf1 {
    message: string;
    type: 'custom_message';
}

export interface SimilarTitleGroupLite {
    cover?: string | null;
    id: number;
    name: string;
    note?: string | null;
    original_release_date: string | null;
}

export interface SimilarTitleGroupsLink {
    group_1: number;
    group_2: number;
    note?: string | null;
}

export interface SimilarWikiArticle {
    id: number;
    title: string;
}

export interface SimilarWikiArticlesLink {
    wiki_article_id_1: number;
    wiki_article_id_2: number;
}

export interface SiteHighlight {
    alias: string;
    created_at: string;
    created_by_id: number;
    enabled: boolean;
    forum_thread_id: number;
    id: number;
    item_id: number;
    item_type: SiteHighlightItemType;
    position: number;
}

export interface SiteHighlightForHome {
    alias: string;
    forum_thread_id: number;
    id: number;
    item_id: number;
    item_image?: string | null;
    item_type: SiteHighlightItemType;
    position: number;
}

export type SiteHighlightItemType = 'title_group' | 'series' | 'artist';

/** Query of the paginated ratings of every title group, optionally only the ones written by
`user_id`, filtered like [`TitleGroupRatingSearchQuery`] (no `content` matches every rating). */
export interface SiteWideTitleGroupRatingSearchQuery {
    content?: string | null;
    maximum_rating: number;
    minimum_rating: number;
    order_by_column: TitleGroupRatingSearchOrderByColumn;
    order_by_direction: OrderByDirection;
    page: number;
    page_size: number;
    user_id?: number | null;
}

export type SnatchedTorrentBonusPointsTransferredTo = 'uploader' | 'current_seeders';

export type Source = 'CD' | 'Vinyl' | 'Web' | 'Soundboard' | 'SACD' | 'DAT' | 'Cassette' | 'Blu-Ray' | 'LaserDisc' | 'HD-DVD' | 'HDTV' | 'PDTV' | 'TV' | 'VHS' | 'Mixed' | 'Physical Book' | 'DVD' | 'Unknown';

export interface StaffPm {
    created_at: string;
    created_by_id: number;
    id: number;
    resolved: boolean;
    subject: string;
}

export interface StaffPmHierarchy {
    created_at: string;
    created_by: UserLiteAvatar;
    id: number;
    messages: Array<StaffPmMessageHierarchy>;
    resolved: boolean;
    subject: string;
}

export interface StaffPmMessage {
    content: string;
    created_at: string;
    created_by_id: number;
    id: number;
    staff_pm_id: number;
}

export interface StaffPmMessageHierarchy {
    content: string;
    created_at: string;
    created_by: UserLiteAvatar;
    id: number;
}

export interface StaffPmMessageHierarchyLite {
    created_at: string;
    created_by: UserLiteAvatar;
}

export interface StaffPmOverview {
    created_at: string;
    created_by: UserLiteAvatar;
    id: number;
    last_message: StaffPmMessageHierarchyLite;
    resolved: boolean;
    subject: string;
}

export type StatsInterval = 'hour' | 'day' | 'week' | 'month' | 'year';

/** `name` is the name or title of the subscribed item */
export type SubscriptionOrderByColumn = 'name' | 'subscribed_at';

export type TagMatchMode = 'all' | 'any';

export interface TitleGroup {
    category?: TitleGroupCategory | null;
    content_type: ContentType;
    country_from?: string | null;
    covers: Array<string>;
    created_at: string;
    created_by_id: number;
    description: string;
    external_links: Array<string>;
    id: number;
    /** the links of the master group, shared with its other title groups */
    master_group_external_links: Array<string>;
    master_group_id?: number | null;
    name: string;
    name_aliases: Array<string>;
    original_language?: Language | null;
    original_release_date: string | null;
    original_release_date_only_year_known: boolean;
    platform?: Platform | null;
    /** the collected ratings of the title group on external websites */
    public_ratings: Array<PublicRating>;
    screenshots: Array<string>;
    series_id?: number | null;
    tagline?: string | null;
    tags: Array<string>;
    trailers: Array<string>;
    updated_at: string;
    /** mean of the ratings of the title group, None when there is none */
    user_rating_average?: number | null;
    user_rating_count: number;
}

export interface TitleGroupAndAssociatedData {
    affiliated_artists: Array<AffiliatedArtistHierarchy>;
    affiliated_entities: Array<AffiliatedEntityHierarchy>;
    bookmark_id?: number | null;
    collages: Array<TitleGroupCollage>;
    edition_groups: Array<EditionGroupHierarchy>;
    in_same_master_group: Array<MasterGroupEntry>;
    is_subscribed_to_comments: boolean;
    is_subscribed_to_torrents: boolean;
    master_group?: MasterGroup | null;
    /** the requesting user's rating of this title group */
    own_rating?: TitleGroupRating | null;
    related_threads: Array<RelatedForumThread>;
    series?: SeriesLite | null;
    similar_title_groups: Array<SimilarTitleGroupLite>;
    title_group: TitleGroup;
    title_group_comments: Array<TitleGroupCommentHierarchy>;
    torrent_requests: Array<TorrentRequestHierarchyLite>;
}

export interface TitleGroupAppliedTag {
    created_at: string;
    created_by: UserLite;
    tag_id: number;
    tag_name: string;
    /** `tags` holds every tag applied to the title group, `edition_groups` is always empty */
    title_group: TitleGroupHierarchyLite;
    /** amount of tags applied by `created_by` on any title group, within the requested time range */
    user_applied_tags_amount: number;
}

export type TitleGroupAppliedTagOrderByColumn = 'tag_name' | 'username' | 'title_group_name' | 'created_at' | 'title_group_tags_amount' | 'content_type' | 'user_applied_tags_amount';

/** How many title groups share an attribute value, such as a content type. */
export interface TitleGroupAttributeCountDataPoint {
    attribute_value: string;
    count: number;
}

export interface TitleGroupBookmark {
    created_at: string;
    description?: string | null;
    id: number;
    title_group_id: number;
    user_id: number;
}

export type TitleGroupCategory = 'Ep' | 'Album' | 'Single' | 'Soundtrack' | 'Anthology' | 'Compilation' | 'Remix' | 'Bootleg' | 'Mixtape' | 'ConcertRecording' | 'DjMix' | 'FeatureFilm' | 'ShortFilm' | 'Game' | 'Program' | 'Illustrated' | 'Periodical' | 'Book' | 'Article' | 'Manual' | 'Other';

/** a collage containing a given title group, with the user who added it there */
export interface TitleGroupCollage {
    added_by: UserLite;
    category: CollageCategory;
    cover?: string | null;
    created_at: string;
    description: string;
    entries_amount: number;
    id: number;
    last_entry_at: string;
    name: string;
    tags: Array<string>;
}

export interface TitleGroupComment {
    answers_to_comment_id?: number | null;
    content: string;
    created_at: string;
    created_by_id: number;
    id: number;
    locked: boolean;
    refers_to_torrent_id?: number | null;
    title_group_id: number;
    updated_at: string;
}

export interface TitleGroupCommentHierarchy {
    answers_to_comment_id?: number | null;
    /** the rating the author gave to the title group, if they rated it */
    author_rating?: number | null;
    content: string;
    created_at: string;
    created_by: UserLiteAvatar;
    created_by_id: number;
    id: number;
    locked: boolean;
    refers_to_torrent_id?: number | null;
    title_group_id: number;
    updated_at: string;
}

export interface TitleGroupCommentSearchQuery {
    content?: string | null;
    page: number;
    page_size: number;
}

export interface TitleGroupCommentSearchResult {
    content: string;
    created_at: string;
    created_by: UserLite;
    id: number;
    title_group_id: number;
    title_group_name: string;
}

/** A title group comment displayed outside of its title group: it carries the title group it
was written on. */
export interface TitleGroupCommentWithLocation {
    answers_to_comment_id?: number | null;
    /** the rating the author gave to the title group, if they rated it */
    author_rating?: number | null;
    content: string;
    created_at: string;
    created_by: UserLiteAvatar;
    created_by_id: number;
    id: number;
    locked: boolean;
    refers_to_torrent_id?: number | null;
    title_group_id: number;
    updated_at: string;
    title_group_name: string;
}

export interface TitleGroupHierarchyLite {
    affiliated_artists: Array<AffiliatedArtistLite>;
    category?: TitleGroupCategory | null;
    content_type: ContentType;
    covers: Array<string>;
    edition_groups: Array<EditionGroupHierarchyLite>;
    id: number;
    name: string;
    original_release_date: string | null;
    original_release_date_only_year_known: boolean;
    platform?: Platform | null;
    /** the collected ratings of the title group on external websites */
    public_ratings: Array<PublicRating>;
    series?: SeriesLite | null;
    tags: Array<string>;
    user_rating_average?: number | null;
    user_rating_count: number;
}

export interface TitleGroupLite {
    content_type: ContentType;
    covers: Array<string>;
    edition_groups: Array<EditionGroupInfoLite>;
    id: number;
    name: string;
    original_release_date: string | null;
    original_release_date_only_year_known: boolean;
    platform?: Platform | null;
    series?: SeriesLite | null;
}

/** A user's rating (percentage from 0 to 100) of a title group, optionally explained by a
BBCode comment. A user has at most one per title group. */
export interface TitleGroupRating {
    comment?: string | null;
    created_at: string;
    id: number;
    rating: number;
    title_group_id: number;
    updated_at: string;
    user_id: number;
}

export interface TitleGroupRatingHierarchy {
    comment?: string | null;
    created_at: string;
    created_by: UserLiteAvatar;
    id: number;
    rating: number;
    updated_at: string;
}

export type TitleGroupRatingSearchOrderByColumn = 'created_at' | 'rating';

/** Query of the paginated ratings of a title group whose rating is within
`minimum_rating..=maximum_rating` and whose comment contains `content` (case insensitive, empty
matches every rating). */
export interface TitleGroupRatingSearchQuery {
    content: string;
    maximum_rating: number;
    minimum_rating: number;
    order_by_column: TitleGroupRatingSearchOrderByColumn;
    order_by_direction: OrderByDirection;
    page: number;
    page_size: number;
    title_group_id: number;
}

/** A rating displayed outside of its title group. */
export interface TitleGroupRatingWithTitleGroup {
    comment?: string | null;
    created_at: string;
    created_by: UserLite;
    id: number;
    rating: number;
    title_group: TitleGroupHierarchyLite;
    updated_at: string;
}

/** Aggregates over every title group of a single catalog, be it an artist, a series or a collage,
without any period filter: unlike the torrent stats, these describe the catalog of that entry
rather than its upload activity. */
export interface TitleGroupStatsResponse {
    content_types: Array<TitleGroupAttributeCountDataPoint>;
    title_groups_per_release_year: Array<TitleGroupsPerReleaseYearDataPoint>;
}

export interface TitleGroupSubscription {
    affiliated_artists: Array<AffiliatedArtistLite>;
    category?: TitleGroupCategory | null;
    content_type: ContentType;
    covers: Array<string>;
    edition_groups: Array<EditionGroupHierarchyLite>;
    id: number;
    name: string;
    original_release_date: string | null;
    original_release_date_only_year_known: boolean;
    platform?: Platform | null;
    /** the collected ratings of the title group on external websites */
    public_ratings: Array<PublicRating>;
    series?: SeriesLite | null;
    tags: Array<string>;
    user_rating_average?: number | null;
    user_rating_count: number;
    subscribed_at: string;
}

export interface TitleGroupTag {
    created_at: string;
    created_by_id: number;
    id: number;
    name: string;
    synonyms: Array<string>;
}

export interface TitleGroupTagEnriched {
    created_at: string;
    created_by: UserLite;
    deleted_at?: string | null;
    deleted_by?: UserLite | null;
    deletion_reason?: string | null;
    id: number;
    name: string;
    synonyms: Array<string>;
    uses: number;
}

export interface TitleGroupTagLite {
    id: number;
    name: string;
    synonyms: Array<string>;
}

export type TitleGroupTagSearchOrderByColumn = 'created_at' | 'uses' | 'name' | 'created_by' | 'deleted_at' | 'deleted_by';

export interface TitleGroupsPerReleaseYearDataPoint {
    count: number;
    /** null when the title group has no release date */
    year?: number | null;
}

export interface TopArtist {
    id: number;
    name: string;
    picture?: string | null;
    /** in the period of the top */
    snatches: number;
}

/** The periods end now, `last_day` is the last 24 hours */
export type TopPeriod = 'last_day' | 'last_week' | 'last_month' | 'last_year' | 'all_time';

export interface TopTitleGroup {
    /** in the period of the top */
    snatches: number;
    /** without its edition groups */
    title_group: TitleGroupHierarchyLite;
}

export interface Torrent {
    bonus_points_snatch_cost: number;
    container: string;
    created_at: string;
    created_by_id: number;
    deleted_at: string;
    deleted_by_id?: number | null;
    description?: string | null;
    download_factor: number;
    edition_group_id: number;
    extra_text?: string | null;
    extras: Array<Extras>;
    features: Array<Features>;
    file_amount_per_type: { [key: string]: number; };
    file_list: TorrentFileList;
    grabbed: number;
    id: number;
    info_hash: Array<number>;
    leechers: number;
    log_checksum?: LogChecksum | null;
    log_deductions?: Array<LogDeduction> | null;
    log_score?: number | null;
    logs: Array<string>;
    media: TorrentMedia;
    mediainfo?: string | null;
    release_group?: string | null;
    release_name?: string | null;
    seeders: number;
    size: number;
    staff_checked: boolean;
    times_completed: number;
    trumpable?: string | null;
    updated_at: string;
    upload_factor: number;
    upload_method: string;
    uploaded_as_anonymous: boolean;
}

export interface TorrentActivitiesOverview {
    bonus_points_formula: string;
    bonus_points_per_day: number;
    bonus_points_update_interval_seconds: number;
}

export interface TorrentActivity {
    bonus_points: number;
    bonus_points_per_day: number;
    completed_at?: string | null;
    downloaded: number;
    first_seen_seeding_at?: string | null;
    grabbed_at?: string | null;
    id: number;
    last_seen_seeding_at?: string | null;
    real_downloaded: number;
    real_uploaded: number;
    seeder: boolean;
    torrent_id: number;
    total_seed_time: number;
    uploaded: number;
    user_id: number;
}

export interface TorrentActivityAndTitleGroup {
    title_group: TitleGroupHierarchyLite;
    torrent_activity: TorrentActivity;
}

export interface TorrentActivityAndUser {
    bonus_points: number;
    completed_at?: string | null;
    downloaded: number;
    first_seen_seeding_at?: string | null;
    grabbed_at?: string | null;
    last_seen_seeding_at?: string | null;
    real_downloaded: number;
    real_uploaded: number;
    seeder: boolean;
    total_seed_time: number;
    uploaded: number;
    user: UserLite;
}

export type TorrentActivityOfTorrentOrderByColumn = 'username' | 'seeder' | 'uploaded' | 'real_uploaded' | 'downloaded' | 'real_downloaded' | 'total_seed_time' | 'bonus_points' | 'grabbed_at' | 'completed_at' | 'first_seen_seeding_at' | 'last_seen_seeding_at';

export type TorrentActivityOrderByColumn = 'grabbed_at' | 'total_seed_time' | 'uploaded' | 'downloaded' | 'torrent_size' | 'torrent_seeders' | 'bonus_points' | 'bonus_points_per_day' | 'first_seen_seeding_at' | 'last_seen_seeding_at';

export interface TorrentClient {
    agent: string;
    first_seen_at: string;
    ip: string;
    last_seen_at: string;
    port: number;
    real_downloaded: number;
    real_uploaded: number;
}

export interface TorrentClientStatsDataPoint {
    client: string;
    count: number;
}

export type TorrentDeletionReason = 'trumped' | 'duplicate' | 'other';

export interface TorrentDeletionsStatsDataPoint {
    count: number;
    duplicate: number;
    other: number;
    period: string;
    trumped: number;
}

export interface TorrentFileEntry {
    name: string;
    size: number;
}

export interface TorrentFileList {
    files: Array<TorrentFileEntry>;
    parent_folder: string;
}

export interface TorrentHierarchy {
    bonus_points_snatch_cost: number;
    container: string;
    created_at: string;
    created_by?: UserLite | null;
    created_by_id?: number | null;
    description?: string | null;
    download_factor: number;
    edition_group_id: number;
    extra_text?: string | null;
    extras: Array<Extras>;
    features: Array<Features>;
    file_amount_per_type: { [key: string]: number; };
    file_list: TorrentFileList;
    grabbed: number;
    id: number;
    /** Last time a peer was seen seeding this torrent. Only set when it has no seeders left. */
    last_seeded_at?: string | null;
    leechers: number;
    log_checksum?: LogChecksum | null;
    log_deductions?: Array<LogDeduction> | null;
    log_score?: number | null;
    logs: Array<string>;
    media: TorrentMedia;
    mediainfo?: string | null;
    peer_status?: PeerStatus | null;
    release_group?: string | null;
    release_name?: string | null;
    reports: Array<TorrentReport>;
    /** When the current user last sent a reseed request for this torrent, if one is still
outstanding. Only set when the torrent has no seeders left. */
    reseed_request_sent_at?: string | null;
    seeders: number;
    size: number;
    staff_checked: boolean;
    times_completed: number;
    trumpable?: string | null;
    updated_at: string;
    upload_factor: number;
    upload_method: string;
    uploaded_as_anonymous: boolean;
}

export interface TorrentHierarchyLite {
    bonus_points_snatch_cost: number;
    container: string;
    created_at: string;
    created_by?: UserLite | null;
    download_factor: number;
    edition_group_id: number;
    extra_text?: string | null;
    extras: Array<Extras>;
    features: Array<Features>;
    grabbed: number;
    id: number;
    leechers: number;
    log_checksum?: LogChecksum | null;
    log_score?: number | null;
    media: TorrentMedia;
    peer_status?: PeerStatus | null;
    release_group?: string | null;
    release_name?: string | null;
    reports: Array<TorrentReport>;
    seeders: number;
    size: number;
    staff_checked: boolean;
    times_completed: number;
    trumpable?: string | null;
    upload_factor: number;
    upload_method: string;
    /** `created_by` is only filled for the uploader themselves and for the users allowed to see
the information hidden by the paranoia settings, this tells them the upload is anonymous. */
    uploaded_as_anonymous: boolean;
}

/** The media attributes of a torrent, depending on its media kind */
export type TorrentMedia = TorrentMediaOneOf | TorrentMediaOneOf1 | TorrentMediaOneOf2 | TorrentMediaOneOf3 | TorrentMediaOneOf4;

/** The columns of the media attributes, as sent by the client */
export interface TorrentMediaAttributes {
    /** in kb/s */
    audio_bitrate?: number | null;
    audio_bitrate_sampling?: AudioBitrateSampling | null;
    audio_channels?: AudioChannels | null;
    audio_codec?: AudioCodec | null;
    /** in seconds */
    duration?: number | null;
    languages: Array<Language>;
    subtitle_languages: Array<Language>;
    version?: string | null;
    video_codec?: VideoCodec | null;
    video_resolution?: VideoResolution | null;
    video_resolution_other_x?: number | null;
    video_resolution_other_y?: number | null;
}

export interface TorrentMediaOneOf {
    audio_bitrate?: number | null;
    audio_bitrate_sampling?: AudioBitrateSampling | null;
    audio_channels?: AudioChannels | null;
    audio_codec?: AudioCodec | null;
    duration?: number | null;
    languages: Array<Language>;
    media_kind: 'video';
    subtitle_languages: Array<Language>;
    video_codec?: VideoCodec | null;
    video_resolution?: VideoResolution | null;
    video_resolution_other_x?: number | null;
    video_resolution_other_y?: number | null;
}

export interface TorrentMediaOneOf1 {
    audio_bitrate?: number | null;
    audio_bitrate_sampling?: AudioBitrateSampling | null;
    audio_codec?: AudioCodec | null;
    duration?: number | null;
    media_kind: 'music';
}

/** podcasts and audiobooks */
export interface TorrentMediaOneOf2 {
    audio_bitrate?: number | null;
    audio_bitrate_sampling?: AudioBitrateSampling | null;
    audio_codec?: AudioCodec | null;
    duration?: number | null;
    languages: Array<Language>;
    media_kind: 'spoken_audio';
}

export interface TorrentMediaOneOf3 {
    languages: Array<Language>;
    media_kind: 'ebook';
}

export interface TorrentMediaOneOf4 {
    languages: Array<Language>;
    media_kind: 'software';
    version?: string | null;
}

export interface TorrentReport {
    description: string;
    id: number;
    reported_at: string;
    reported_by: UserLite;
    reported_torrent_id: number;
}

export interface TorrentRequest {
    /** only set for books */
    book_format?: BookFormat | null;
    container: Array<string>;
    created_at: string;
    created_by_id: number;
    description?: string | null;
    edition_name?: string | null;
    features: Array<Features>;
    filled_at?: string | null;
    filled_by_torrent_id?: number | null;
    filled_by_user_id?: number | null;
    id: number;
    media: TorrentRequestMedia;
    release_group?: string | null;
    source: Array<Source>;
    title_group_id: number;
    updated_at: string;
}

export interface TorrentRequestAndAssociatedData {
    affiliated_artists: Array<AffiliatedArtistHierarchy>;
    comments: Array<TorrentRequestCommentHierarchy>;
    filled_by_user?: UserLite | null;
    is_subscribed_to_comments: boolean;
    series: SeriesLite;
    title_group: TitleGroup;
    torrent_request: TorrentRequest;
    /** Only returned to users with the manage_unfilled_requests permission */
    unfills: Array<TorrentRequestUnfillHierarchy>;
    votes: Array<TorrentRequestVoteHierarchy>;
}

export interface TorrentRequestBounty {
    bonus_points: number;
    upload: number;
}

export interface TorrentRequestComment {
    content: string;
    created_at: string;
    created_by_id: number;
    id: number;
    torrent_request_id: number;
    updated_at: string;
}

export interface TorrentRequestCommentHierarchy {
    content: string;
    created_at: string;
    created_by: UserLiteAvatar;
    created_by_id: number;
    id: number;
    torrent_request_id: number;
    updated_at: string;
}

/** A torrent request comment displayed outside of its torrent request: it carries the title
group the request was made for. */
export interface TorrentRequestCommentWithLocation {
    content: string;
    created_at: string;
    created_by: UserLiteAvatar;
    created_by_id: number;
    id: number;
    torrent_request_id: number;
    updated_at: string;
    title_group_id: number;
    title_group_name: string;
}

export interface TorrentRequestFill {
    torrent_id: number;
    torrent_request_id: number;
}

export interface TorrentRequestFillResponse {
    filler_is_uploader: boolean;
}

export interface TorrentRequestHierarchyLite {
    bounty: TorrentRequestBounty;
    created_by: UserLite;
    filled_by?: UserLite | null;
    torrent_request: TorrentRequest;
    user_votes_amount: number;
}

/** The media attributes requested, depending on the media kind of the request */
export type TorrentRequestMedia = TorrentMediaOneOf3 | TorrentRequestMediaOneOf | TorrentRequestMediaOneOf1 | TorrentRequestMediaOneOf2 | TorrentRequestMediaOneOf3;

/** The columns of the media attributes, as sent by the client */
export interface TorrentRequestMediaAttributes {
    audio_bitrate_sampling: Array<AudioBitrateSampling>;
    audio_channels: Array<AudioChannels>;
    audio_codec: Array<AudioCodec>;
    languages: Array<Language>;
    /** lowest score a rip log of the torrent must have (0 to 100), no log is required when missing */
    minimum_log_score?: number | null;
    subtitle_languages: Array<Language>;
    video_codec: Array<VideoCodec>;
    video_resolution: Array<VideoResolution>;
    video_resolution_other_x?: number | null;
    video_resolution_other_y?: number | null;
}

export interface TorrentRequestMediaOneOf {
    audio_bitrate_sampling: Array<AudioBitrateSampling>;
    audio_channels: Array<AudioChannels>;
    audio_codec: Array<AudioCodec>;
    languages: Array<Language>;
    media_kind: 'video';
    subtitle_languages: Array<Language>;
    video_codec: Array<VideoCodec>;
    video_resolution: Array<VideoResolution>;
    video_resolution_other_x?: number | null;
    video_resolution_other_y?: number | null;
}

export interface TorrentRequestMediaOneOf1 {
    audio_bitrate_sampling: Array<AudioBitrateSampling>;
    audio_codec: Array<AudioCodec>;
    media_kind: 'music';
    minimum_log_score?: number | null;
}

export interface TorrentRequestMediaOneOf2 {
    audio_bitrate_sampling: Array<AudioBitrateSampling>;
    audio_codec: Array<AudioCodec>;
    languages: Array<Language>;
    media_kind: 'spoken_audio';
}

export interface TorrentRequestMediaOneOf3 {
    languages: Array<Language>;
    media_kind: 'software';
}

export type TorrentRequestSearchOrderBy = 'upload' | 'bonus_points' | 'voters' | 'created_at' | 'requested_by' | 'filled_at' | 'filled_by';

export interface TorrentRequestToDelete {
    id: number;
    /** Optional message sent to the voters, only taken into account when the deletion is done
with the delete_torrent_request permission */
    message?: string | null;
    /** Only taken into account when the deletion is done with the delete_torrent_request permission */
    refund_bounty: boolean;
}

export interface TorrentRequestUnfill {
    reason: string;
    torrent_request_id: number;
}

export interface TorrentRequestUnfillHierarchy {
    filled_at: string;
    filled_by_torrent_id: number;
    filled_by_user: UserLite;
    id: number;
    reason: string;
    unfilled_at: string;
    unfilled_by: UserLite;
}

export interface TorrentRequestVote {
    bounty_bonus_points: number;
    bounty_upload: number;
    created_at: string;
    created_by_id: number;
    id: number;
    torrent_request_id: number;
}

export type TorrentRequestVoteCurrency = 'upload' | 'bonus_points';

export interface TorrentRequestVoteHierarchy {
    bounty_bonus_points: number;
    bounty_upload: number;
    created_at: string;
    created_by: UserLite;
    created_by_id: number;
    id: number;
    torrent_request_id: number;
}

export interface TorrentRequestWithTitleGroupLite {
    affiliated_artists: Array<AffiliatedArtistLite>;
    series?: SeriesLite | null;
    /** when the user subscribed to the request's comments, only set when listing their subscriptions */
    subscribed_at?: string | null;
    title_group: TitleGroupLite;
    torrent_request: TorrentRequestHierarchyLite;
}

export interface TorrentSearch {
    artist_id?: number | null;
    collage_id?: number | null;
    edition_group_book_format?: Array<BookFormat>;
    /** hyphens and spaces are ignored */
    edition_group_isbn_13?: string | null;
    edition_group_name?: string | null;
    edition_group_source?: Array<Source>;
    order_by_column: TorrentSearchOrderByColumn;
    order_by_direction: OrderByDirection;
    /** the domain of the website whose ratings are sorted by with `title_group_public_rating` or `title_group_public_rating_votes`, ignored otherwise */
    order_by_public_rating_domain?: string | null;
    page: number;
    page_size: number;
    series_id?: number | null;
    title_group_category?: Array<TitleGroupCategory>;
    title_group_content_type?: Array<ContentType>;
    title_group_include_empty_groups: boolean;
    title_group_name?: string | null;
    title_group_tags?: string | null;
    torrent_created_by_id?: number | null;
    /** resolved into `torrent_created_by_id` by the search handler */
    torrent_created_by_username?: string | null;
    /** only the torrents this user has a confirmed hit and run on */
    torrent_hit_and_run_by_id?: number | null;
    torrent_language?: Array<Language>;
    torrent_reported?: boolean | null;
    torrent_snatched_by_id?: number | null;
    /** resolved into `torrent_snatched_by_id` by the search handler */
    torrent_snatched_by_username?: string | null;
    torrent_staff_checked?: boolean | null;
    torrent_trumpable?: boolean | null;
    torrent_video_resolution?: Array<VideoResolution>;
    user_id_bookmarks?: number | null;
}

export type TorrentSearchOrderByColumn = 'torrent_created_at' | 'torrent_size' | 'torrent_snatched_at' | 'title_group_original_release_date' | 'torrent_seeders' | 'torrent_leechers' | 'torrent_snatched' | 'torrent_bonus_points_snatch_cost' | 'title_group_user_rating_average' | 'title_group_user_rating_count' | 'title_group_public_rating' | 'title_group_public_rating_votes';

export interface TorrentStatsDataPoint {
    attribute_value?: string | null;
    /** uploads */
    count: number;
    period: string;
    /** sum of the sizes of the snatched torrents */
    snatched_size: number;
    snatches: number;
    total_size: number;
}

export type TorrentStatsGroupBy = 'none' | 'video_resolution' | 'video_codec' | 'audio_codec' | 'audio_channels' | 'audio_bitrate_sampling' | 'container' | 'source' | 'upload_method' | 'content_type' | 'category' | 'platform' | 'original_language' | 'country_from';

export interface TorrentStatsResponse {
    data: Array<TorrentStatsDataPoint>;
    deletions: Array<TorrentDeletionsStatsDataPoint>;
    title_groups_per_release_year: Array<TitleGroupsPerReleaseYearDataPoint>;
    /** site wide, regardless of the selected period */
    total_seeding_size: number;
    unique_uploaders: number;
}

export interface TorrentTitleGroupId {
    title_group_id: number;
}

export interface TorrentToDelete {
    deletion_reason: TorrentDeletionReason;
    extra_information?: string | null;
    id: number;
    replacement_torrent_id?: number | null;
}

export interface TwoFactorAuthenticationCode {
    /** current code of the TOTP app, or one of the recovery codes */
    code: string;
    is_recovery_code: boolean;
}

export interface TwoFactorAuthenticationSecret {
    /** otpauth URL of the secret, shown as a QR code for the TOTP apps to scan */
    otpauth_url: string;
    /** base32 secret, for the TOTP apps that cannot scan the QR code */
    secret: string;
}

export interface UnauthorizedAccess {
    created_at: string;
    id: number;
    missing_permission: UserPermission;
    path: string;
    user: UserLiteAvatar;
}

export type UnauthorizedAccessSortByColumn = 'created_at' | 'missing_permission' | 'username' | 'path';

export interface UpdateConversationsReadStatusForm {
    conversation_ids: Array<number>;
    read: boolean;
}

export interface UpdateUploadedTorrentsAnonymity {
    /** `true` marks every torrent uploaded by the user as anonymous, `false` marks them all as
not anonymous. */
    anonymous: boolean;
}

export interface UpdateUserApplication {
    status: UserApplicationStatus;
    user_application_id: number;
}

export interface UpdateUserCustomTitle {
    custom_title?: string | null;
}

export interface UpdatedUserPermissions {
    permissions: Array<UserPermission>;
}

export interface UploadDiscountTier {
    discount_percent: number;
    threshold_gb: number;
}

export interface UploadImage200Response {
    data: UploadImageResponse;
    side_effects: Array<SideEffect>;
}

export interface UploadImageResponse {
    url: string;
}

export interface UploadInformation {
    allow_uploader_set_torrent_bonus_points_cost: boolean;
    announce_url: string;
    bonus_points_given_on_upload: number;
    default_torrent_bonus_points_cost: number;
    /** External sources available on this instance, built in ones and the ones provided by plugins. */
    external_sources: Array<ExternalSource>;
    upload_page_top_text?: string | null;
}

export interface UploadPriceCalculation {
    base_price: number;
    bytes: number;
    discount_percent: number;
    final_price: number;
}

export interface User {
    artist_comments: number;
    avatar?: string | null;
    average_seeding_time: number;
    banned: boolean;
    bonus_points: number;
    class_locked: boolean;
    class_name: string;
    collages_started: number;
    created_at: string;
    css_sheet_name: string;
    current_streak: number;
    custom_title?: string | null;
    description: string;
    downloaded: number;
    edition_groups: number;
    email: string;
    email_confirmed: boolean;
    forum_posts: number;
    forum_threads: number;
    freeleech_tokens: number;
    highest_streak: number;
    id: number;
    invitations: number;
    invited: number;
    irc_password?: string | null;
    irc_site_embed_enabled: boolean;
    last_seen: string;
    leeching: number;
    max_snatches_per_day?: number | null;
    passkey: string;
    permissions: Array<UserPermission>;
    real_downloaded: number;
    real_uploaded: number;
    registered_from_ip: string;
    request_comments: number;
    requests_filled: number;
    requests_voted: number;
    seeding: number;
    seeding_size: number;
    show_slug_icons: boolean;
    show_upload_method: boolean;
    snatched: number;
    title_group_comments: number;
    title_group_ratings: number;
    title_groups: number;
    torrents: number;
    two_factor_authentication_enabled: boolean;
    uploaded: number;
    username: string;
    warned: boolean;
}

export interface UserApplication {
    applied_from_ip: string;
    body: string;
    created_at: string;
    email: string;
    id: number;
    referral: string;
    staff_note: string;
    status: UserApplicationStatus;
}

export interface UserApplicationHierarchy {
    applied_from_ip: string;
    body: string;
    created_at: string;
    email: string;
    id: number;
    referral: string;
    staff_note: string;
    status: UserApplicationStatus;
    user?: UserLite | null;
}

export type UserApplicationStatus = 'pending' | 'accepted' | 'rejected';

export interface UserBadge {
    badge_type: UserBadgeType;
    category_id: number;
    created_at: string;
    created_by_id: number;
    criteria?: UserBadgeCriteria | null;
    description: string;
    id: number;
    image_url: string;
    is_secret: boolean;
    name: string;
    revoke_when_criteria_unmet: boolean;
    sort_order: number;
}

export interface UserBadgeCategory {
    created_at: string;
    created_by_id: number;
    id: number;
    name: string;
}

export type UserBadgeCriteria = UserBadgeCriteriaOneOf | UserBadgeCriteriaOneOf1 | UserBadgeCriteriaOneOf2 | UserBadgeCriteriaOneOf3 | UserBadgeCriteriaOneOf4 | UserBadgeCriteriaOneOf5;

export interface UserBadgeCriteriaOneOf {
    minimum_title_group_amount: number;
    search: TorrentSearch;
    type: 'torrents_uploaded';
}

export interface UserBadgeCriteriaOneOf1 {
    minimum_post_amount: number;
    minimum_post_character_count: number;
    required_substring?: string | null;
    type: 'forum_posts';
}

export interface UserBadgeCriteriaOneOf2 {
    minimum_thread_amount: number;
    minimum_thread_name_character_count: number;
    required_substring?: string | null;
    type: 'forum_threads';
}

export interface UserBadgeCriteriaOneOf3 {
    calendar_id: number;
    /** only the doors with these names are counted, every door is counted when empty */
    door_names?: Array<string>;
    minimum_opened_door_amount: number;
    type: 'advent_calendar_doors';
}

export interface UserBadgeCriteriaOneOf4 {
    minimum_account_age_in_days: number;
    type: 'account_age';
}

/** counts the ratings between minimum_rating and maximum_rating (inclusive)
given to title groups matching the search */
export interface UserBadgeCriteriaOneOf5 {
    maximum_rating: number;
    minimum_rating: number;
    minimum_rating_amount: number;
    search: TorrentSearch;
    type: 'title_group_ratings';
}

export type UserBadgeListItem = UserBadge | UserBadgeListItemOneOf;

export interface UserBadgeListItemOneOf {
    id: number;
    is_secret: boolean;
}

export interface UserBadgeManualAward {
    badge_id: number;
    note?: string | null;
    user_id: number;
}

export type UserBadgeType = 'manual' | 'torrents_uploaded' | 'forum_posts' | 'forum_threads' | 'advent_calendar_doors' | 'account_age' | 'title_group_ratings';

export interface UserChangedPassword {
    current_password: string;
    new_password: string;
    new_password_verify: string;
}

export interface UserClass {
    automatic_demotion: boolean;
    automatic_promotion: boolean;
    max_snatches_per_day?: number | null;
    name: string;
    new_permissions: Array<UserPermission>;
    previous_user_class?: string | null;
    promotion_allowed_while_warned: boolean;
    promotion_cost_bonus_points: number;
    required_account_age_in_days: number;
    required_average_seeding_time_in_hours: number;
    required_downloaded: number;
    required_forum_posts: number;
    required_forum_posts_in_unique_threads: number;
    required_ratio: number;
    required_seeding_size: number;
    required_title_group_comments: number;
    required_torrent_snatched: number;
    required_torrent_uploads: number;
    required_torrent_uploads_in_unique_title_groups: number;
    required_uploaded: number;
}

export interface UserClassChange {
    class_name: string;
}

export interface UserClassLockStatus {
    class_locked: boolean;
}

export interface UserConfirmedEmail {
    token: string;
}

export interface UserCreatedAPIKey {
    name: string;
    scopes: Array<APIKeyScope>;
}

/** Used to create and to edit a calendar, the doors' positions are their index in the list */
export interface UserCreatedAdventCalendar {
    button_text: string;
    doors: Array<UserCreatedAdventCalendarDoor>;
    late_opening_grace_hours: number;
    late_opening_policy: AdventCalendarLateOpeningPolicy;
    name: string;
    published: boolean;
    staff_notes: string;
    starts_at: string;
    top_message: string;
}

/** Doors without an id are created, doors with an id are updated */
export interface UserCreatedAdventCalendarDoor {
    bonus_points_distribution: AdventCalendarRewardDistribution;
    bonus_points_max: number;
    bonus_points_min: number;
    download_removed_distribution: AdventCalendarRewardDistribution;
    download_removed_max: number;
    download_removed_min: number;
    duration_minutes: number;
    freeleech_tokens_distribution: AdventCalendarRewardDistribution;
    freeleech_tokens_max: number;
    freeleech_tokens_min: number;
    image_url?: string | null;
    invitations_distribution: AdventCalendarRewardDistribution;
    invitations_max: number;
    invitations_min: number;
    /** shown above the passphrase input while the door can be opened */
    locked_message?: string | null;
    name: string;
    opening_message: string;
    passphrase?: string | null;
    staff_notes: string;
    upload_distribution: AdventCalendarRewardDistribution;
    upload_max: number;
    upload_min: number;
    id?: number | null;
}

export interface UserCreatedAffiliatedArtist {
    artist_id: number;
    nickname?: string | null;
    roles: Array<ArtistRole>;
    title_group_id: number;
}

export interface UserCreatedArtist {
    aliases: Array<string>;
    description: string;
    external_links: Array<string>;
    name: string;
    pictures: Array<string>;
}

export interface UserCreatedCollage {
    category: CollageCategory;
    cover?: string | null;
    description: string;
    name: string;
    tags: Array<string>;
}

export interface UserCreatedCollageEntry {
    collage_id: number;
    note?: string | null;
    title_group_id: number;
}

export interface UserCreatedConversation {
    first_message: UserCreatedConversationMessage;
    receiver_id: number;
    subject: string;
}

export interface UserCreatedConversationMessage {
    content: string;
    conversation_id: number;
}

export interface UserCreatedCssSheet {
    css: string;
    name: string;
    preview_image_url: string;
}

export interface UserCreatedDonation {
    amount: number;
    donated_at?: string | null;
    donated_by_id: number;
    note?: string | null;
}

export interface UserCreatedEditionGroup {
    book_format?: BookFormat | null;
    catalogue_number?: string | null;
    isbn_13?: string | null;
    location?: string | null;
    record_label?: string | null;
    covers: Array<string>;
    description?: string | null;
    distributor?: string | null;
    external_links: Array<string>;
    name?: string | null;
    release_date: string | null;
    release_date_only_year_known: boolean;
    source?: Source | null;
    title_group_id: number;
}

export interface UserCreatedForumCategory {
    allowed_user_ids: Array<number>;
    minimum_user_class_name?: string | null;
    name: string;
}

export interface UserCreatedForumPoll {
    forum_thread_id: number;
    options: Array<string>;
    question: string;
}

export interface UserCreatedForumPollVote {
    forum_poll_id: number;
    forum_poll_option_id?: number | null;
}

export interface UserCreatedForumPost {
    content: string;
    forum_thread_id: number;
}

export interface UserCreatedForumPostReaction {
    emoji_id: number;
    forum_post_id: number;
}

export interface UserCreatedForumSubCategory {
    allowed_user_ids: Array<number>;
    forum_category_id: number;
    minimum_user_class_name?: string | null;
    name: string;
    new_threads_restricted: boolean;
}

export interface UserCreatedForumThread {
    first_post: UserCreatedForumPost;
    forum_sub_category_id: number;
    name: string;
}

export interface UserCreatedGift {
    bonus_points: number;
    freeleech_tokens: number;
    message: string;
    receiver_id: number;
}

export interface UserCreatedSeries {
    banners: Array<string>;
    covers: Array<string>;
    description: string;
    name: string;
}

export interface UserCreatedStaffNote {
    content: string;
}

export interface UserCreatedStaffPm {
    first_message: UserCreatedStaffPmMessage;
    subject: string;
}

export interface UserCreatedStaffPmMessage {
    content: string;
    staff_pm_id: number;
}

export interface UserCreatedTitleGroup {
    affiliated_artists: Array<UserCreatedAffiliatedArtist>;
    category?: TitleGroupCategory | null;
    content_type: ContentType;
    country_from?: string | null;
    covers: Array<string>;
    description: string;
    external_links: Array<string>;
    master_group_id?: number | null;
    name: string;
    name_aliases: Array<string>;
    original_language?: Language | null;
    original_release_date: string | null;
    original_release_date_only_year_known: boolean;
    platform?: Platform | null;
    screenshots: Array<string>;
    series_id?: number | null;
    tagline?: string | null;
    tags: Array<string>;
    trailers: Array<string>;
}

export interface UserCreatedTitleGroupBookmark {
    description?: string | null;
    title_group_id: number;
}

export interface UserCreatedTitleGroupComment {
    answers_to_comment_id?: number | null;
    content: string;
    refers_to_torrent_id?: number | null;
    title_group_id: number;
}

export interface UserCreatedTitleGroupRating {
    comment?: string | null;
    rating: number;
    title_group_id: number;
}

export interface UserCreatedTitleGroupTag {
    name: string;
}

export interface UserCreatedTorrentReport {
    description: string;
    reported_torrent_id: number;
}

export interface UserCreatedTorrentRequest {
    audio_bitrate_sampling: Array<AudioBitrateSampling>;
    audio_channels: Array<AudioChannels>;
    audio_codec: Array<AudioCodec>;
    languages: Array<Language>;
    /** lowest score a rip log of the torrent must have (0 to 100), no log is required when missing */
    minimum_log_score?: number | null;
    subtitle_languages: Array<Language>;
    video_codec: Array<VideoCodec>;
    video_resolution: Array<VideoResolution>;
    video_resolution_other_x?: number | null;
    video_resolution_other_y?: number | null;
    /** required for books and cleared for the other content types, it decides if the request is for an
ebook or an audiobook */
    book_format?: BookFormat | null;
    container: Array<string>;
    description?: string | null;
    edition_name?: string | null;
    features: Array<Features>;
    initial_vote: UserCreatedTorrentRequestVote;
    release_group?: string | null;
    source: Array<Source>;
    title_group_id: number;
}

export interface UserCreatedTorrentRequestComment {
    content: string;
    torrent_request_id: number;
}

export interface UserCreatedTorrentRequestVote {
    bounty_bonus_points: number;
    bounty_upload: number;
    torrent_request_id: number;
}

export interface UserCreatedUserApplication {
    body: string;
    email: string;
    referral: string;
}

export interface UserCreatedUserBadge {
    badge_type: UserBadgeType;
    category_id: number;
    criteria?: UserBadgeCriteria | null;
    description: string;
    image_url: string;
    is_secret: boolean;
    name: string;
    revoke_when_criteria_unmet: boolean;
}

export interface UserCreatedUserBadgeCategory {
    name: string;
}

export interface UserCreatedUserClass {
    automatic_demotion: boolean;
    automatic_promotion: boolean;
    max_snatches_per_day?: number | null;
    name: string;
    new_permissions: Array<UserPermission>;
    previous_user_class?: string | null;
    promotion_allowed_while_warned: boolean;
    promotion_cost_bonus_points: number;
    required_account_age_in_days: number;
    required_average_seeding_time_in_hours: number;
    required_downloaded: number;
    required_forum_posts: number;
    required_forum_posts_in_unique_threads: number;
    required_ratio: number;
    required_seeding_size: number;
    required_title_group_comments: number;
    required_torrent_snatched: number;
    required_torrent_uploads: number;
    required_torrent_uploads_in_unique_title_groups: number;
    required_uploaded: number;
}

export interface UserCreatedUserWarning {
    ban: boolean;
    expires_at?: string | null;
    reason: string;
    user_id: number;
}

export interface UserCreatedWikiArticle {
    body: string;
    title: string;
}

export interface UserEarnedBadge {
    awarded_at: string;
    awarded_by_id?: number | null;
    badge_id: number;
    id: number;
    note?: string | null;
    user_id: number;
}

export interface UserEarnedBadgeWithDetails {
    awarded_at: string;
    awarded_by_id?: number | null;
    badge_category_id: number;
    badge_description: string;
    badge_id: number;
    badge_image_url: string;
    badge_is_secret: boolean;
    badge_name: string;
    badge_type: UserBadgeType;
    id: number;
    note?: string | null;
    user_id: number;
}

export interface UserEarnedBadges {
    earned_badges: Array<UserEarnedBadgeWithDetails>;
    user: UserLite;
}

export interface UserEditChangeLogResult {
    edited_at: string;
    edited_by: UserLiteAvatar;
    edits: { [key: string]: FieldEdit; };
    id: number;
    item_id: number;
    item_type: string;
}

export type UserEditChangeLogSortByColumn = 'edited_at' | 'edited_by' | 'item_type';

export interface UserLite {
    banned: boolean;
    id: number;
    username: string;
    warned: boolean;
}

export interface UserLiteAvatar {
    avatar?: string | null;
    banned: boolean;
    class_name: string;
    custom_title?: string | null;
    id: number;
    username: string;
    warned: boolean;
}

export type UserPermission = 'upload_torrent' | 'download_torrent' | 'create_torrent_request' | 'immune_activity_pruning' | 'edit_title_group' | 'edit_title_group_comment' | 'edit_edition_group' | 'edit_torrent' | 'edit_artist' | 'delete_artist' | 'delete_title_group' | 'edit_collage' | 'delete_collage' | 'edit_series' | 'delete_series' | 'remove_title_group_from_series' | 'edit_torrent_request' | 'edit_forum_post' | 'edit_forum_thread' | 'pin_forum_thread' | 'lock_forum_thread' | 'edit_forum_sub_category' | 'edit_forum_category' | 'create_forum_category' | 'create_forum_sub_category' | 'create_forum_thread' | 'create_forum_post' | 'delete_forum_category' | 'delete_forum_sub_category' | 'delete_forum_thread' | 'delete_forum_post' | 'delete_title_group_comment' | 'delete_torrent_request_comment' | 'delete_torrent_request' | 'send_pm' | 'create_css_sheet' | 'edit_css_sheet' | 'read_staff_pm' | 'reply_staff_pm' | 'resolve_staff_pm' | 'unresolve_staff_pm' | 'manage_title_group_tags' | 'edit_title_group_tag' | 'delete_torrent' | 'request_reseed' | 'set_torrent_staff_checked' | 'get_user_application' | 'update_user_application' | 'warn_user' | 'ban_user' | 'remove_user_warning' | 'edit_user' | 'generate_reset_password_token' | 'disable_user_two_factor_authentication' | 'create_wiki_article' | 'edit_wiki_article' | 'link_similar_wiki_articles' | 'create_user_class' | 'edit_user_class' | 'delete_user_class' | 'set_and_view_user_permissions' | 'lock_user_class' | 'change_user_class' | 'edit_arcadia_settings' | 'create_donation' | 'edit_donation' | 'delete_donation' | 'search_donation' | 'search_users' | 'search_unauthorized_access' | 'search_user_edit_change_logs' | 'delete_user_edit_change_log' | 'view_torrent_peers_and_activities' | 'edit_torrent_up_down_factors' | 'delete_collage_entry' | 'delete_torrent_report' | 'see_foreign_torrent_clients' | 'set_user_custom_title' | 'merge_title_group' | 'delete_edition_group' | 'move_torrent_to_other_edition_group' | 'view_stats_details' | 'read_all_conversations' | 'create_user_badge' | 'edit_user_badge' | 'delete_user_badge' | 'view_invisible_user_badges' | 'create_user_badge_category' | 'edit_user_badge_category' | 'delete_user_badge_category' | 'award_user_badge' | 'revoke_user_badge' | 'manage_site_highlights' | 'manage_related_forum_thread' | 'create_forum_poll_vote' | 'use_maintenance_tools' | 'edit_torrent_trumpable' | 'link_similar_title_group' | 'unlink_similar_title_group' | 'send_mass_pm' | 'see_paranoia_hidden_user_info' | 'see_foreign_bonus_points_logs' | 'react_to_content' | 'view_foreign_invitations' | 'view_foreign_hit_and_runs' | 'write_user_staff_note' | 'edit_user_staff_notes' | 'view_foreign_user_staff_notes' | 'view_registration_ips' | 'manage_advent_calendars' | 'manage_unfilled_requests' | 'rate_title_groups' | 'delete_title_group_rating';

/** How the users of a search are matched against the searched permissions. */
export type UserPermissionMatchMode = 'any' | 'all';

/** The registration ip of a user and its stored check, every check field is `None` when it was
not checked. */
export interface UserRegistrationIp {
    asn?: string | null;
    city?: string | null;
    country?: string | null;
    country_code?: string | null;
    is_hosting?: boolean | null;
    is_proxy?: boolean | null;
    is_tor?: boolean | null;
    is_vpn?: boolean | null;
    latitude?: number | null;
    longitude?: number | null;
    organization?: string | null;
    provider?: string | null;
    region?: string | null;
    registered_from_ip: string;
}

export interface UserRequestedPasswordReset {
    email: string;
}

export interface UserResetPassword {
    new_password: string;
    new_password_verify: string;
    token: string;
}

/** The criteria selecting users, shared by the user search and the actions applied to every user
matching it. */
export interface UserSearchFilter {
    hide_banned: boolean;
    permissions?: Array<UserPermission> | null;
    permissions_match?: UserPermissionMatchMode | null;
    registered_after?: string | null;
    registered_before?: string | null;
    username?: string | null;
}

export type UserSearchOrderBy = 'username' | 'created_at' | 'uploaded' | 'downloaded' | 'torrents' | 'title_groups' | 'title_group_comments' | 'forum_posts' | 'forum_threads' | 'bonus_points' | 'seeding' | 'last_seen' | 'title_group_tags_applied' | 'class';

/** A user as seen in the user search. Like in [`PublicUser`], every statistic that the user can
hide with their paranoia settings is set to `None` when the requesting user may not see it. */
export interface UserSearchResult {
    avatar?: string | null;
    banned: boolean;
    bonus_points?: number | null;
    class_name: string;
    created_at?: string | null;
    downloaded?: number | null;
    forum_posts?: number | null;
    forum_threads?: number | null;
    id: number;
    last_seen?: string | null;
    paranoia_hidden_stats: Array<DisplayableUserStats>;
    seeding?: number | null;
    title_group_comments?: number | null;
    title_group_tags_applied: number;
    title_groups?: number | null;
    torrents?: number | null;
    uploaded?: number | null;
    username: string;
    warned: boolean;
}

export interface UserSettings {
    css_sheet_name: string;
    irc_site_embed_enabled: boolean;
    paranoia_hidden_lists: Array<HideableUserList>;
    paranoia_hidden_stats: Array<DisplayableUserStats>;
    show_slug_icons: boolean;
    show_upload_method: boolean;
}

/** The settings of a user, with the additional information that is only read, never written
with the settings. */
export interface UserSettingsResponse {
    css_sheet_name: string;
    irc_site_embed_enabled: boolean;
    paranoia_hidden_lists: Array<HideableUserList>;
    paranoia_hidden_stats: Array<DisplayableUserStats>;
    show_slug_icons: boolean;
    show_upload_method: boolean;
    /** Amount of torrents the user uploaded anonymously. The anonymity of the uploaded torrents
is changed with the dedicated endpoint. */
    anonymous_uploaded_torrents: number;
    /** Amount of torrents the user uploaded without being anonymous. */
    non_anonymous_uploaded_torrents: number;
}

/** A note a staff member left on the profile of a user, along with the member of the staff who
wrote it. */
export interface UserStaffNoteWithAuthor {
    author_id: number;
    author_username: string;
    content: string;
    created_at: string;
    id: number;
    user_id: number;
}

export interface UserStatsDataPoint {
    count: number;
    period: string;
}

export interface UserStatsResponse {
    /** users repartition per country, from their registration ip */
    countries: Array<CountryStatsDataPoint>;
    /** registrations per period */
    data: Array<UserStatsDataPoint>;
    /** users that registered during the period */
    new_users: number;
    /** torrent clients repartition */
    torrent_clients: Array<TorrentClientStatsDataPoint>;
}

/** Query of the paginated list of every title group comment written by a user. */
export interface UserTitleGroupCommentSearchQuery {
    created_by_id: number;
    page: number;
    page_size: number;
}

/** Query of the paginated list of every torrent request comment written by a user. */
export interface UserTorrentRequestCommentSearchQuery {
    created_by_id: number;
    page: number;
    page_size: number;
}

export type UserTorrentsArchiveKind = 'uploaded' | 'snatched';

export interface UserWarning {
    ban: boolean;
    created_at: string;
    created_by_id: number;
    expires_at?: string | null;
    id: number;
    reason: string;
    removed_at?: string | null;
    removed_by_id?: number | null;
    user_id: number;
}

export type VideoCodec = 'mpeg1' | 'mpeg2' | 'XviD' | 'DivX' | 'h264' | 'h265' | 'vc-1' | 'vp9' | 'av1' | 'BD50' | 'UHD100' | 'DVD5' | 'DVD9' | 'VP6' | 'RV40' | 'WMV2' | 'WMV1';

export type VideoResolution = 'NTSC' | 'PAL' | 'Other' | '360p' | '480p' | '480i' | '576i' | '576p' | '720p' | '1080p' | '1080i' | '1440p' | '2160p' | '4320p';

export interface WarnUser201Response {
    data: UserWarning;
    side_effects: Array<SideEffect>;
}

export interface WikiArticle {
    body: string;
    created_at: string;
    created_by_id: number;
    id: number;
    title: string;
    updated_at: string;
    updated_by_id: number;
}

export interface WikiArticleHierarchy {
    body: string;
    created_at: string;
    created_by: UserLite;
    id: number;
    similar_wiki_articles: Array<SimilarWikiArticle>;
    title: string;
    updated_at: string;
    updated_by: UserLite;
}

export type WikiSearchOrderByColumn = 'title' | 'created_at' | 'updated_at';

export interface WikiSearchResult {
    created_at: string;
    id: number;
    title: string;
    updated_at: string;
}

