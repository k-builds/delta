// The backdrop: pixel stars drifting past, and a new planet at every segment.

import { useEffect, useRef } from "react";

// Speeds are in screen widths per second.
const CRUISE = 0.006;
const WARP = 1.2;

/** Cyan to pink. Skips green and red, which mean added and removed. */
export const hueOf = (segment: number) => 200 + ((segment * 30) % 150);

export function Space({ segment }: { segment: number }) {
  return (
    <div aria-hidden className="nebula pointer-events-none fixed inset-0 -z-10 overflow-hidden">
      <Stars segment={segment} />
      <Planet key={segment} segment={segment} />
    </div>
  );
}

function Stars({ segment }: { segment: number }) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const speed = useRef(CRUISE);
  const previous = useRef(segment);

  // Changing segment gives a burst of speed, forwards or backwards, which then fades.
  useEffect(() => {
    if (segment !== previous.current) speed.current = segment > previous.current ? WARP : -WARP;
    previous.current = segment;
  }, [segment]);

  useEffect(() => {
    const canvas = canvasRef.current!;
    const context = canvas.getContext("2d")!;
    const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
    const stars = Array.from({ length: 160 }, () => ({
      x: Math.random(),
      y: Math.random(),
      depth: 0.2 + Math.random() * 0.8,
    }));
    let last = performance.now();
    let frame = 0;

    const draw = (now: number) => {
      const seconds = Math.min((now - last) / 1000, 0.1);
      last = now;
      speed.current += (CRUISE - speed.current) * seconds * 3;

      if (canvas.width !== innerWidth || canvas.height !== innerHeight) {
        canvas.width = innerWidth;
        canvas.height = innerHeight;
      }
      context.clearRect(0, 0, canvas.width, canvas.height);
      context.fillStyle = "white";
      for (const star of stars) {
        star.x = (star.x - speed.current * star.depth * seconds + 1) % 1;
        const size = Math.ceil(star.depth * 2);
        const streak = Math.floor(Math.abs(speed.current) * star.depth * 120);
        context.globalAlpha = star.depth * 0.7;
        context.fillRect(Math.round(star.x * canvas.width), Math.round(star.y * canvas.height), size + streak, size);
      }
      if (!still) frame = requestAnimationFrame(draw);
    };
    frame = requestAnimationFrame(draw);
    return () => cancelAnimationFrame(frame);
  }, []);

  return <canvas ref={canvasRef} className="absolute inset-0 size-full" />;
}

const PLANET_PIXELS = 72;
// A 4x4 Bayer matrix: the classic pixel-art way to blend a few shades.
const DITHER = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];

function Planet({ segment }: { segment: number }) {
  const canvasRef = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const context = canvasRef.current!.getContext("2d")!;
    const radius = PLANET_PIXELS / 2;
    for (let py = 0; py < PLANET_PIXELS; py++) {
      for (let px = 0; px < PLANET_PIXELS; px++) {
        const x = (px + 0.5) / radius - 1;
        const y = (py + 0.5) / radius - 1;
        if (x * x + y * y > 1) continue;
        const z = Math.sqrt(1 - x * x - y * y);
        const light = Math.max(0, -0.6 * x - 0.6 * y + 0.5 * z);
        const bands = 0.15 * Math.sin(y * (6 + segment * 2) + Math.sin(x * 3 + segment));
        const dither = DITHER[(py % 4) * 4 + (px % 4)] / 16;
        const shade = Math.max(0, Math.min(4, Math.floor((light + bands) * 4 + dither)));
        context.fillStyle = `oklch(${0.16 + shade * 0.11} ${0.04 + shade * 0.025} ${hueOf(segment)})`;
        context.fillRect(px, py, 1, 1);
      }
    }
  }, [segment]);

  return (
    <canvas
      ref={canvasRef}
      width={PLANET_PIXELS}
      height={PLANET_PIXELS}
      className="absolute -right-28 -bottom-32 size-[432px] opacity-70 [image-rendering:pixelated] motion-safe:animate-arrive"
    />
  );
}
