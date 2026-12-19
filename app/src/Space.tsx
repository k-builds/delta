// The backdrop: fine stars drifting past, which streak by when the reader flies to another segment.

import { useEffect, useRef } from "react";

// Speeds are in screen sizes per second.
const CRUISE = { x: 0.004, y: 0.001 };
const WARP = 1.1;

/** Where the reader is, and the direction (length 1, or 0 for no flight) they flew to get there. */
export type Flight = { segment: number; x: number; y: number };

/** Cyan to pink. Skips green and red, which mean added and removed. */
export const hueOf = (segment: number) => 200 + ((segment * 30) % 150);

export function Space({ flight }: { flight: Flight }) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const speed = useRef({ ...CRUISE });

  // A new flight gives a burst of speed, which then fades.
  useEffect(() => {
    if (flight.x || flight.y) speed.current = { x: flight.x * WARP, y: flight.y * WARP };
  }, [flight]);

  useEffect(() => {
    const canvas = canvasRef.current!;
    const context = canvas.getContext("2d")!;
    const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
    const stars = Array.from({ length: 260 }, () => ({
      x: Math.random(),
      y: Math.random(),
      // Cubed, so most stars are far away and only a few are near.
      depth: 0.15 + Math.random() ** 3 * 0.85,
    }));
    let last = performance.now();
    let frame = 0;

    const draw = (now: number) => {
      const seconds = Math.min((now - last) / 1000, 0.1);
      last = now;
      const { current } = speed;
      current.x += (CRUISE.x - current.x) * seconds * 3;
      current.y += (CRUISE.y - current.y) * seconds * 3;

      const width = Math.round(innerWidth * devicePixelRatio);
      const height = Math.round(innerHeight * devicePixelRatio);
      if (canvas.width !== width || canvas.height !== height) {
        canvas.width = width;
        canvas.height = height;
      }
      context.clearRect(0, 0, width, height);
      context.strokeStyle = "white";
      context.lineCap = "round";
      for (const star of stars) {
        star.x = (star.x - current.x * star.depth * seconds + 1) % 1;
        star.y = (star.y - current.y * star.depth * seconds + 1) % 1;
        const x = star.x * width;
        const y = star.y * height;
        // The tail is how far the star moved in the last tenth of a second.
        const tail = star.depth * 0.1;
        context.globalAlpha = 0.25 + star.depth * 0.6;
        context.lineWidth = (0.8 + star.depth * 1.4) * devicePixelRatio;
        context.beginPath();
        context.moveTo(x, y);
        context.lineTo(x + current.x * tail * width + 0.01, y + current.y * tail * height);
        context.stroke();
      }
      if (!still) frame = requestAnimationFrame(draw);
    };
    frame = requestAnimationFrame(draw);
    return () => cancelAnimationFrame(frame);
  }, []);

  return (
    <div aria-hidden className="nebula pointer-events-none fixed inset-0 -z-10 overflow-hidden">
      <canvas ref={canvasRef} className="absolute inset-0 size-full" />
    </div>
  );
}
