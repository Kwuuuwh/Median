import { createFileRoute } from "@tanstack/react-router";
import { InventoryPage } from "@/pages/index/InventoryPage";

export const Route = createFileRoute("/")({
  component: InventoryPage,
});
