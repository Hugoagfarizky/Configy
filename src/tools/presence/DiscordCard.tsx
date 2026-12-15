import { useEffect, useState } from "react";
import { BrandLogo } from "../../components/BrandLogo";
import type { Card } from "./model";

/** An image that steps aside when it can't load (offline, or a bad link). */
export function RemoteImage({ src, className, fallback }: { src: string; className: string; fallback?: string }) {
  const [failed, setFailed] = useState(false);
  useEffect(() => setFailed(false), [src]);
  if (failed || !src) {
    return (
      <span aria-hidden="true" className={`${className} inline-flex items-center justify-center bg-black/25 text-white/80 font-semibold`}>
        {fallback?.[0]}
      </span>
    );
  }
  return <img src={src} alt="" className={className} onError={() => setFailed(true)} draggable={false} />;
}

/** How the presence looks on a Discord profile. */
export function DiscordCard({ card, off }: { card: Card; off: boolean }) {
  return (
    <div className="bento-hero rounded-[28px] p-5 self-start min-w-0 col-start-1 row-start-2 overflow-hidden">
      <div className="flex items-center gap-2 text-xs mb-3 text-[var(--text-on-hero-muted)]">
        <BrandLogo size={16} />
        <span className="font-semibold text-[var(--text-on-hero)]">Preview</span>
        <span className="ml-auto">{card.sample ? "Sample data" : "Latest data"}</span>
      </div>

      <div className={`rounded-2xl bg-[#1e1f22] text-[#dbdee1] p-4 transition-opacity ${off ? "opacity-45" : ""}`}>
        <div className="text-xs font-semibold mb-2.5">{card.verb}</div>
        <div className="flex gap-3.5">
          <div className="relative shrink-0 size-[72px]">
            <RemoteImage src={card.largeImage} fallback={card.name} className="size-[72px] rounded-xl object-cover" />
            {card.smallImage && (
              <RemoteImage
                src={card.smallImage}
                className="absolute -right-1.5 -bottom-1.5 size-6 rounded-full bg-[#1e1f22] ring-[3px] ring-[#1e1f22] object-contain"
              />
            )}
          </div>
          <div className="min-w-0 flex-1 text-sm leading-[1.4]">
            <div className="font-semibold text-white truncate">{card.name}</div>
            {card.details && <div className="truncate" title={card.details}>{card.details}</div>}
            {card.state && <div className="truncate" title={card.state}>{card.state}</div>}
            {card.elapsed && <div className="tabular text-[#4fc283] text-xs mt-0.5">12:34</div>}
          </div>
        </div>
        {card.buttons.length > 0 && (
          <div className="mt-3 grid gap-2">
            {card.buttons.map((button, i) => (
              <div key={i} className="h-8 px-3 rounded-lg bg-[#3b3c43] text-white text-sm font-medium flex items-center justify-center">
                <span className="truncate">{button.label}</span>
              </div>
            ))}
          </div>
        )}
      </div>

      <p className="mt-3 text-xs text-[var(--text-on-hero-muted)] truncate">
        {off ? "Switched off, so nothing is shown on Discord" : `In the member list: ${card.verb} ${card.memberList}`}
      </p>
    </div>
  );
}
