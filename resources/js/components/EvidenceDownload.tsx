export function EvidenceDownload({ controlId }: { controlId: string }) {
    return (
        <div className="mt-5 rounded-xl bg-white p-4">
            <a
                className="inline-block py-2 font-semibold text-[#15695f] underline"
                href={`/controls/${controlId}/evidence.csv`}
                aria-describedby="csv-guidance"
                download
            >
                Download full control CSV
            </a>
            <p id="csv-guidance" className="text-sm text-slate-600">
                Includes all combinations, even archived ones, regardless of filters. Spreadsheets may interpret names
                as formulas. Import text columns as text.
            </p>
        </div>
    );
}
