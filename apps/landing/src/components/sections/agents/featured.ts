import { adapters } from "@/lib/data/adapters";
import { scripts } from "./script";

export const featured = adapters.filter((adapter) => adapter.identifier in scripts);
