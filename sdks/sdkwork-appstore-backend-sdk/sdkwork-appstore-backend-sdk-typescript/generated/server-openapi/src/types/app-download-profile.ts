export interface AppDownloadProfile {
  /** Store application identity (`appstore_application.id`). */
  appId: string;
  /** Absolute http(s) scan target of the mobile-app code. Absent when the application publishes no mobile-app code. */
  mobileAppQrUrl?: string;
  /** Absolute http(s) scan target of the mini-program code. Absent when the application publishes no mini-program code. */
  miniprogramQrUrl?: string;
  /** Named mini-program platform of `miniprogramQrUrl`. */
  miniprogramPlatformCode?: 'wechat' | 'alipay' | 'douyin' | 'qq';
  /** Operator subject of the last write. */
  updatedBy?: string;
  /** Optimistic concurrency token; 0 means never written. */
  version: number;
  /** Timestamp of the last operator write. */
  updatedAt?: string;
}
