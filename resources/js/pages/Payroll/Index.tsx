import { Head, Link, useForm } from '@inertiajs/react';

interface Payroll {
    id: number;
    name: string;
    tanggal_awal_gaji: string;
    tanggal_akhir_gaji: string;
    gaji_bersih: number;
    total_potongan: number;
}

const money = (amount: number) => new Intl.NumberFormat('id-ID', { style: 'currency', currency: 'IDR', maximumFractionDigits: 0 }).format(amount);

export default function Index({ payroll }: { payroll: Payroll[] }) {
    const current = new Date();
    const form = useForm({ month: current.getMonth() + 1, year: current.getFullYear() });

    return (
        <main className="min-h-screen bg-slate-100 px-4 py-8 sm:px-8">
            <Head title="Penggajian · Sigaji" />
            <section className="mx-auto max-w-6xl rounded-2xl bg-white p-6 shadow-sm">
                <Link href="/" className="text-sm font-semibold text-emerald-700">← Dashboard</Link>
                <h1 className="mt-4 text-2xl font-bold text-slate-900">Penggajian</h1>
                <p className="mt-1 text-sm text-slate-500">100 catatan payroll terbaru pada unit aktif.</p>
                <form onSubmit={(event) => { event.preventDefault(); form.post('/payroll/generate'); }} className="mt-6 flex flex-wrap items-end gap-3 rounded-xl bg-slate-50 p-4">
                    <label className="text-sm font-medium text-slate-700">Bulan<input type="number" min="1" max="12" value={form.data.month} onChange={(event) => form.setData('month', Number(event.target.value))} className="mt-1 block w-28 rounded-lg border border-slate-300 bg-white px-3 py-2" /></label>
                    <label className="text-sm font-medium text-slate-700">Tahun<input type="number" min="2000" max="2100" value={form.data.year} onChange={(event) => form.setData('year', Number(event.target.value))} className="mt-1 block w-32 rounded-lg border border-slate-300 bg-white px-3 py-2" /></label>
                    <button disabled={form.processing} className="rounded-lg bg-emerald-700 px-4 py-2 font-semibold text-white hover:bg-emerald-800 disabled:opacity-50">Buat payroll</button>
                    {form.errors.month && <p className="w-full text-sm text-rose-600">{form.errors.month}</p>}
                </form>
                <div className="mt-6 overflow-x-auto">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b text-xs uppercase tracking-wide text-slate-500"><tr><th className="p-3">Karyawan</th><th className="p-3">Periode</th><th className="p-3">Gaji bersih</th><th className="p-3">Potongan</th></tr></thead>
                        <tbody className="divide-y divide-slate-100">{payroll.map((item) => <tr key={item.id}><td className="p-3 font-medium text-slate-900">{item.name}</td><td className="p-3">{item.tanggal_awal_gaji} s/d {item.tanggal_akhir_gaji}</td><td className="p-3">{money(item.gaji_bersih)}</td><td className="p-3">{money(item.total_potongan)}</td></tr>)}</tbody>
                    </table>
                    {payroll.length === 0 && <p className="py-8 text-center text-slate-500">Belum ada catatan penggajian.</p>}
                </div>
            </section>
        </main>
    );
}
