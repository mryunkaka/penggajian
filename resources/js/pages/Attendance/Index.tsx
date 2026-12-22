import { Head, Link } from '@inertiajs/react';

interface Attendance {
    id: number;
    name: string;
    tanggal: string | null;
    status: string | null;
    jam_masuk: string | null;
    jam_keluar: string | null;
    total_menit_terlambat: number;
}

export default function Index({ attendance }: { attendance: Attendance[] }) {
    return (
        <main className="min-h-screen bg-slate-100 px-4 py-8 sm:px-8">
            <Head title="Absensi · Sigaji" />
            <section className="mx-auto max-w-6xl rounded-2xl bg-white p-6 shadow-sm">
                <Link href="/" className="text-sm font-semibold text-emerald-700">← Dashboard</Link>
                <h1 className="mt-4 text-2xl font-bold text-slate-900">Absensi</h1>
                <p className="mt-1 text-sm text-slate-500">100 catatan terbaru pada unit aktif.</p>
                <Link href="/attendance/create" className="mt-5 inline-block rounded-lg bg-emerald-700 px-4 py-2 font-semibold text-white hover:bg-emerald-800">Tambah absensi</Link>
                <div className="mt-6 overflow-x-auto">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b text-xs uppercase tracking-wide text-slate-500"><tr><th className="p-3">Tanggal</th><th className="p-3">Karyawan</th><th className="p-3">Status</th><th className="p-3">Masuk</th><th className="p-3">Keluar</th><th className="p-3">Terlambat</th></tr></thead>
                        <tbody className="divide-y divide-slate-100">{attendance.map((item) => <tr key={item.id}><td className="p-3">{item.tanggal ?? '—'}</td><td className="p-3 font-medium text-slate-900">{item.name}</td><td className="p-3">{item.status ?? '—'}</td><td className="p-3">{item.jam_masuk ?? '—'}</td><td className="p-3">{item.jam_keluar ?? '—'}</td><td className="p-3">{item.total_menit_terlambat} menit</td></tr>)}</tbody>
                    </table>
                    {attendance.length === 0 && <p className="py-8 text-center text-slate-500">Belum ada catatan absensi.</p>}
                </div>
            </section>
        </main>
    );
}
