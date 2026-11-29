export interface ReleaseArtifact {
  id: string;
  artifactNo: string;
  releaseId: string;
  platform: string;
  architecture: string;
  packageFormat: string;
  artifactStatus: string;
  fileSizeBytes: string;
  contentType: string;
  checksumSha256: string;
  minOsVersion?: string;
  createdAt: string;
  updatedAt: string;
}
