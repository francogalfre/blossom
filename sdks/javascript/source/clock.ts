import type { Moment } from "../generated/contract";
import { type Reply, asked } from "./host";

export const clock = {
  now(): Reply<Moment> {
    return asked(() => blossom.now());
  },
};
