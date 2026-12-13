import { InventoryPage } from '@/pages/index/InventoryPage';
import { createFileRoute } from '@tanstack/react-router';

export const Route = createFileRoute("/")({
  component: InventoryPage,
});
