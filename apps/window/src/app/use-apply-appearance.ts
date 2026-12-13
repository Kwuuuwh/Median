import { useLayoutEffect } from 'react';

import { useSettings } from '@/entities/settings';
import { applyAppearance } from '@/shared/lib/apply-appearance';

export function useApplyAppearance(): void {
  const { data: snapshot } = useSettings();

  useLayoutEffect(() => {
    applyAppearance(snapshot.settings);
  }, [snapshot]);
}
