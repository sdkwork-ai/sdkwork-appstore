export interface AppDownloadProfileUpdateRequest {
  /** Mobile-app scan target, absolute http(s). Empty clears it. */
  mobileAppQrUrl: string;
  /** Mini-program scan target, absolute http(s). Empty clears it. */
  miniprogramQrUrl: string;
  /** Mini-program platform token; empty when unnamed or when `miniprogramQrUrl` is empty. */
  miniprogramPlatformCode: '' | 'wechat' | 'alipay' | 'douyin' | 'qq';
}
