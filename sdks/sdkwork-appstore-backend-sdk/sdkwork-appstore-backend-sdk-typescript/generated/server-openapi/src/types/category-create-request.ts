import type { CategoryLocalizationInput } from './category-localization-input';

export interface CategoryCreateRequest {
  /** Stable platform code. Omit to let the backend derive a unique code from the display name. */
  categoryCode?: string;
  parentCategoryId?: string;
  categoryLevel?: number;
  sortOrder?: number;
  iconMediaResourceId?: string;
  localizations?: CategoryLocalizationInput[];
}
