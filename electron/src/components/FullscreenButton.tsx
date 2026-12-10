"use client";

import React from "react";
import { Button } from "./ui/button";
import { Icon } from "./Icon";
import { useFullscreenStore } from "@/stores/fullscreenStore";

export function FullscreenButton() {
  const isFullscreen = useFullscreenStore((s) => s.isFullscreen);
  const setFullscreen = useFullscreenStore((s) => s.setFullscreen);
  const initFromEnvironment = useFullscreenStore((s) => s.initFromEnvironment);

  // We initalize button as fullscreen true if we are on QiTechOS
  React.useEffect(() => {
    initFromEnvironment();
  }, [initFromEnvironment]);

  return (
    <Button
      onClick={() => setFullscreen(!isFullscreen)}
      className="px-6 py-7"
      variant="ghost"
    >
      <Icon name={isFullscreen ? "lu:Minimize" : "lu:Maximize"} />
      {isFullscreen ? null : "Fullscreen"}
    </Button>
  );
}
