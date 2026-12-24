export function Evening({ className }: { className: string }) {
    return (
        <svg aria-hidden="true" className={className} preserveAspectRatio="xMaxYMid slice" viewBox="0 0 600 248">
            <defs>
                <radialGradient id="sky" cx="61%" cy="70%" r="68%">
                    <stop stopColor="#ffd48b" />
                    <stop offset=".32" stopColor="#ec8d75" />
                    <stop offset=".68" stopColor="#776387" />
                    <stop offset="1" stopColor="#192b42" />
                </radialGradient>
                <linearGradient id="night">
                    <stop stopColor="#192b42" />
                    <stop offset=".5" stopColor="#192b42" stopOpacity="0" />
                </linearGradient>
                <path id="pine" d="M0 0l-9 32 5-2-11 25 7-3-12 24 17-2v9h6v-9l17 2-12-24 7 3-11-25 5 2z" />
            </defs>
            <path fill="url(#sky)" d="M0 0h600v248H0z" />
            <g fill="#fff2c8">
                <circle cx="355" cy="141" r="42" />
                <circle cx="180" cy="84" r="1.4" />
                <circle cx="280" cy="32" r="1" />
                <circle cx="400" cy="55" r="1.6" />
                <circle cx="510" cy="24" r="1" />
                <path d="M460 67l2 6 6 2-6 1-2 6-1-6-6-1 6-2zM245 56l1 5 5 1-5 1-1 5-1-5-5-1 5-1z" />
            </g>
            <path fill="#ffccaa" opacity=".6" d="M205 121l113-4 25 4zm177-15 83-3 23 3zm-91 25 83-2 12 2z" />
            <path fill="#93617a" d="M0 140l176-35 90 49 21-7 56 16 59-18 46 4 152-66v165H0z" />
            <path fill="#534f72" d="M0 170l205-36 110 45 84-17 110 8 91-37v115H0z" />
            <path fill="#35435f" d="M0 131q146 3 257 48t343-34v103H0z" />
            <g fill="#162941">
                <use href="#pine" transform="translate(220 101) scale(1.4)" />
                <use href="#pine" transform="translate(256 134)" />
                <use href="#pine" transform="translate(565 64) scale(1.8)" />
                <use href="#pine" transform="translate(534 112) scale(1.25)" />
                <path d="M395 211v-47l35-37h63l29 37v47z" />
                <path d="M481 122h10v26h-10z" />
                <path fill="#39445d" d="M395 211v-47l35-37 33 37v47z" />
                <path fill="none" stroke="#ffcf93" strokeWidth="3" d="M387 171l43-45 41 45" />
                <path fill="#ffd787" d="M411 171h10v16h-10zm14 0h10v16h-10zm54 3h8v13h-8zm11 0h8v13h-8z" />
                <path d="M0 171q153-13 272 33t328-34v78H0z" />
            </g>
            <path fill="url(#night)" d="M0 0h600v248H0z" />
        </svg>
    );
}
