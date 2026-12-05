import React from "react";
import {
  LOOP_RADIUS,
  LOOP_STRAIGHT_LENGTH,
  LoopLayout,
  chairToPoint,
  trackOutlinePath,
} from "./chairliftLayout";
import { ChairSection } from "./chairliftNamespace";

type Chair = {
  id: number;
  section: ChairSection;
  meter: number;
  marked: boolean;
};

type Props = {
  chairs: Chair[];
  layout: LoopLayout;
};

const CHAIR_COLOR = "#2563eb";
const MARK_COLOR = "#F59E0B";

/**
 * Übergangsanzeige bis zur neuen Oberfläche (Schritt 3): Bergfahrt unten
 * (links → rechts), Talfahrt oben (rechts → links). Sessel in den Stationen
 * sind unsichtbar.
 */
export function ChairliftLoop({ chairs, layout }: Props) {
  const width = LOOP_STRAIGHT_LENGTH + 2 * LOOP_RADIUS;
  const height = 2 * LOOP_RADIUS;
  const padding = 28;

  const visibleChairs = chairs.filter(
    (chair) => chair.section === "Up" || chair.section === "Down",
  );

  return (
    <svg
      viewBox={`${-padding} ${-padding} ${width + padding * 2} ${height + padding * 2}`}
      className="h-full w-full"
    >
      <path
        d={trackOutlinePath()}
        fill="none"
        stroke="currentColor"
        strokeWidth={4}
        className="text-muted-foreground/40"
      />

      <text
        x={LOOP_RADIUS}
        y={-10}
        textAnchor="middle"
        className="fill-muted-foreground text-xs"
      >
        Talstation
      </text>
      <text
        x={LOOP_RADIUS + LOOP_STRAIGHT_LENGTH}
        y={-10}
        textAnchor="middle"
        className="fill-muted-foreground text-xs"
      >
        Bergstation
      </text>
      <text
        x={LOOP_RADIUS + LOOP_STRAIGHT_LENGTH}
        y={14}
        textAnchor="end"
        className="fill-muted-foreground text-xs"
      >
        ← Talfahrt
      </text>
      <text
        x={LOOP_RADIUS}
        y={height + 20}
        className="fill-muted-foreground text-xs"
      >
        Bergfahrt →
      </text>

      {visibleChairs.map((chair) => {
        const { x, y } = chairToPoint(chair.section, chair.meter, layout);
        return (
          <circle
            key={chair.id}
            cx={x}
            cy={y}
            r={chair.marked ? 8 : 6}
            fill={chair.marked ? MARK_COLOR : CHAIR_COLOR}
            stroke="white"
            strokeWidth={1.5}
          >
            <title>{`Sessel ${chair.id} – ${chair.meter.toFixed(1)} m`}</title>
          </circle>
        );
      })}
    </svg>
  );
}
