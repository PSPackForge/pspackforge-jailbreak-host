// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Copyright (c) 2026 Enyutech LLC (PSPackForge). Author: David Rodriguez.

import { useId } from "react";

/**
 * First-party PSPackForge Jailbreak Host emblem (Breakout Companion Badge —
 * Console-Forge PS5 over cell bars + Unlocked Padlock seal; Enyutech LLC artwork).
 */
export function BrandEmblem({ className = "h-10 w-10" }: { className?: string }) {
  const uid = useId().replace(/:/g, "");
  const bgId = `jb-bg-${uid}`;
  const borderId = `jb-border-${uid}`;
  const ledId = `jb-led-${uid}`;
  const badgeId = `jb-badge-${uid}`;
  const clipId = `jb-clip-${uid}`;

  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      viewBox="0 0 1024 1024"
      fill="none"
      className={className}
      aria-label="PSPackForge Jailbreak Host Emblem"
    >
      <defs>
        <linearGradient id={bgId} x1="128" y1="80" x2="896" y2="944" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stopColor="#18243B" />
          <stop offset="55%" stopColor="#0F172A" />
          <stop offset="100%" stopColor="#070B14" />
        </linearGradient>
        <linearGradient id={borderId} x1="96" y1="96" x2="928" y2="928" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stopColor="#4F46E5" />
          <stop offset="100%" stopColor="#06B6D4" />
        </linearGradient>
        <linearGradient id={ledId} x1="64" y1="18" x2="64" y2="114" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stopColor="#22D3EE" />
          <stop offset="52%" stopColor="#06B6D4" />
          <stop offset="100%" stopColor="#4F46E5" />
        </linearGradient>
        <linearGradient id={badgeId} x1="640" y1="620" x2="920" y2="900" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stopColor="#22D3EE" />
          <stop offset="55%" stopColor="#06B6D4" />
          <stop offset="100%" stopColor="#4F46E5" />
        </linearGradient>
        <clipPath id={clipId}>
          <rect x="54" y="54" width="916" height="916" rx="202" />
        </clipPath>
      </defs>

      <rect x="48" y="48" width="928" height="928" rx="208" fill={`url(#${bgId})`} />

      <g clipPath={`url(#${clipId})`}>
        <g stroke="#334155" strokeWidth="24" opacity="0.55">
          <line x1="196" y1="54" x2="196" y2="970" />
          <line x1="354" y1="54" x2="354" y2="310" />
          <line x1="354" y1="710" x2="354" y2="970" />
          <line x1="670" y1="54" x2="670" y2="310" />
          <line x1="670" y1="710" x2="670" y2="970" />
          <line x1="828" y1="54" x2="828" y2="970" />
        </g>

        <g transform="translate(88 94) scale(6.0)">
          <path
            d="M37 25C43 20.5 53 18.5 64 18.5C75 18.5 85 20.5 91 25L95 114C95 115.657 93.657 117 92 117H36C34.343 117 33 115.657 33 114L37 25Z"
            fill="#0F172A"
          />
          <path d="M39.5 28.5C37.2 54 36.2 82 36 113.5" stroke={`url(#${ledId})`} strokeWidth="3.4" strokeLinecap="round" />
          <path d="M88.5 28.5C90.8 54 91.8 82 92 113.5" stroke={`url(#${ledId})`} strokeWidth="3.4" strokeLinecap="round" />
          <path
            d="M21 15.5C20.6 13.8 22.3 12.6 23.8 13.5L36.2 21C37.3 21.7 37.9 22.9 37.8 24.2C35.2 53.5 34.4 83.2 34.4 114.5C34.4 115.9 33.3 117 31.9 117H22.2C20.7 117 19.6 115.7 19.8 114.2C22.4 88 23.5 55.5 21 15.5Z"
            fill="#E2E8F0"
          />
          <path
            d="M107 15.5C107.4 13.8 105.7 12.6 104.2 13.5L91.8 21C90.7 21.7 90.1 22.9 90.2 24.2C92.8 53.5 93.6 83.2 93.6 114.5C93.6 115.9 94.7 117 96.1 117H105.8C107.3 117 108.4 115.7 108.2 114.2C105.6 88 104.5 55.5 107 15.5Z"
            fill="#E2E8F0"
          />
          <path d="M48 61.5L63.2 70V87.5L48 79V61.5Z" fill="#4F46E5" />
          <path d="M80 61.5L64.8 70V87.5L80 79V61.5Z" fill="#06B6D4" />
          <path d="M50.5 59.5L64 67.2L77.5 59.5" stroke="#67E8F9" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" />
          <path d="M64 43L79.5 51.8L64 60.5L48.5 51.8L64 43Z" fill="#67E8F9" />
          <path d="M64 48L70.5 51.7L64 55.4L57.5 51.7L64 48Z" fill="#0F172A" fillOpacity="0.72" />
        </g>

        <circle cx="776" cy="776" r="158" fill="#070B14" />
        <circle cx="776" cy="776" r="142" fill={`url(#${badgeId})`} stroke="#A5F3FC" strokeWidth="6" />
        <circle cx="776" cy="776" r="122" fill="#0B1325" />
        <path
          d="M744 770 V734 C744 708 762 692 784 692 C804 692 818 704 822 722"
          stroke="#67E8F9"
          strokeWidth="20"
          strokeLinecap="round"
          fill="none"
        />
        <rect x="716" y="768" width="120" height="94" rx="22" fill={`url(#${badgeId})`} />
        <circle cx="776" cy="808" r="14" fill="#070B14" />
        <rect x="770" y="814" width="12" height="24" rx="5" fill="#070B14" />
      </g>

      <rect x="54" y="54" width="916" height="916" rx="202" stroke={`url(#${borderId})`} strokeWidth="14" />
    </svg>
  );
}
