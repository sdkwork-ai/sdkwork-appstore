/** Operator-owned scan targets of the application download detail page (`/app/{appId}`). Absent when the application publishes no scannable code. */
export interface ListingDownloadProfile {
  /** Mobile-app code target (absolute URL). */
  mobileAppQrUrl?: string;
  /** Mini-program code target (absolute URL). */
  miniprogramQrUrl?: string;
  /** Named mini-program platform of `miniprogramQrUrl`. */
  miniprogramPlatformCode?: 'wechat' | 'alipay' | 'douyin' | 'qq';
}
