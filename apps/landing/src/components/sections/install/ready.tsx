import { motion } from "motion/react";
import { Flipbook } from "@/components/ui/flipbook";
import { flower } from "@/lib/sprites/flower";

export function ReadyNotice() {
  return (
    <motion.div
      initial={{ opacity: 0, scale: 0.6 }}
      animate={{ opacity: 1, scale: 1 }}
      transition={{ type: "spring", stiffness: 300, damping: 16 }}
      className="mt-auto flex items-center justify-center gap-3 pt-6 font-sans"
    >
      <Flipbook frames={flower} className="w-8 animate-hover" />
      <span>Blossom is in your notch.</span>
    </motion.div>
  );
}
