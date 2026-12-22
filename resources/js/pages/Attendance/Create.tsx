import { Head, Link, useForm } from '@inertiajs/react';

interface Employee {
    id: number;
    name: string;
}

interface Props {
    employees: Employee[];
}

const statuses = ['hadir', 'sakit', 'izin', 'cuti', 'alpa', 'wfh', 'off'];

export default function Create({ employees }: Props) {
    const form = useForm({
        user_id: employees[0]?.id.toString() ?? '',
        tanggal: new Date().toISOString().slice(0, 10),
        status: 'hadir',
        shift: '',
        jam_masuk: '',
        jam_keluar: '',
        lembur: 0,
        keterangan_lembur: '',
        potongan_kehadiran: 0,
        keterangan_kehadiran: '',
        potongan_ijin: 0,
        keterangan_ijin: '',
        potongan_khusus: 0,
        keterangan_potongan: '',
        keterangan_khusus: '',
    });

    function submit(event: React.FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.post('/attendance');
    }

    return (
        <main className="min-h-screen bg-slate-100 px-4 py-8 sm:px-8">
            <Head title="Tambah absensi · Sigaji" />
            <section className="mx-auto max-w-3xl rounded-2xl bg-white p-6 shadow-sm">
                <Link href="/attendance" className="text-sm font-semibold text-emerald-700">← Absensi</Link>
                <h1 className="mt-4 text-2xl font-bold text-slate-900">Tambah absensi</h1>
                <form onSubmit={submit} className="mt-6 grid gap-4 sm:grid-cols-2">
                    <label className="text-sm font-medium text-slate-700">Karyawan<select value={form.data.user_id} onChange={(event) => form.setData('user_id', event.target.value)} required className="mt-1 block w-full rounded-lg border border-slate-300 px-3 py-2">{employees.map((item) => <option key={item.id} value={item.id}>{item.name}</option>)}</select></label>
                    <label className="text-sm font-medium text-slate-700">Tanggal<input type="date" value={form.data.tanggal} onChange={(event) => form.setData('tanggal', event.target.value)} required className="mt-1 block w-full rounded-lg border border-slate-300 px-3 py-2" /></label>
                    <label className="text-sm font-medium text-slate-700">Status<select value={form.data.status} onChange={(event) => form.setData('status', event.target.value)} className="mt-1 block w-full rounded-lg border border-slate-300 px-3 py-2">{statuses.map((status) => <option key={status} value={status}>{status}</option>)}</select></label>
                    <label className="text-sm font-medium text-slate-700">Shift<input type="number" min="1" max="20" value={form.data.shift} onChange={(event) => form.setData('shift', event.target.value)} className="mt-1 block w-full rounded-lg border border-slate-300 px-3 py-2" /></label>
                    <label className="text-sm font-medium text-slate-700">Jam masuk<input type="time" value={form.data.jam_masuk} onChange={(event) => form.setData('jam_masuk', event.target.value)} className="mt-1 block w-full rounded-lg border border-slate-300 px-3 py-2" /></label>
                    <label className="text-sm font-medium text-slate-700">Jam keluar<input type="time" value={form.data.jam_keluar} onChange={(event) => form.setData('jam_keluar', event.target.value)} className="mt-1 block w-full rounded-lg border border-slate-300 px-3 py-2" /></label>
                    <label className="text-sm font-medium text-slate-700">Lembur (Rp)<input type="number" min="0" value={form.data.lembur} onChange={(event) => form.setData('lembur', Number(event.target.value))} className="mt-1 block w-full rounded-lg border border-slate-300 px-3 py-2" /></label>
                    <label className="text-sm font-medium text-slate-700">Potongan khusus (Rp)<input type="number" min="0" value={form.data.potongan_khusus} onChange={(event) => form.setData('potongan_khusus', Number(event.target.value))} className="mt-1 block w-full rounded-lg border border-slate-300 px-3 py-2" /></label>
                    {form.errors.user_id && <p className="text-sm text-rose-600">{form.errors.user_id}</p>}
                    {form.errors.tanggal && <p className="text-sm text-rose-600">{form.errors.tanggal}</p>}
                    {form.errors.status && <p className="text-sm text-rose-600">{form.errors.status}</p>}
                    <button disabled={form.processing || employees.length === 0} className="rounded-lg bg-emerald-700 px-4 py-3 font-semibold text-white hover:bg-emerald-800 disabled:opacity-50">Simpan absensi</button>
                </form>
            </section>
        </main>
    );
}
