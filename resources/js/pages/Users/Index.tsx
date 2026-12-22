import { Head, Link } from '@inertiajs/react';

interface Employee {
    id: number;
    name: string;
    email: string;
    role: string;
    jabatan: string | null;
    kode_absensi: string | null;
}

export default function Index({ employees }: { employees: Employee[] }) {
    return (
        <main className="min-h-screen bg-slate-100 px-4 py-8 sm:px-8">
            <Head title="Karyawan · Sigaji" />
            <section className="mx-auto max-w-6xl rounded-2xl bg-white p-6 shadow-sm">
                <Link href="/" className="text-sm font-semibold text-emerald-700">← Dashboard</Link>
                <h1 className="mt-4 text-2xl font-bold text-slate-900">Karyawan</h1>
                <p className="mt-1 text-sm text-slate-500">Maksimal 100 karyawan dari unit aktif.</p>
                <div className="mt-6 overflow-x-auto">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b text-xs uppercase tracking-wide text-slate-500"><tr><th className="p-3">Nama</th><th className="p-3">Jabatan</th><th className="p-3">Kode absensi</th><th className="p-3">Email</th><th className="p-3">Role</th></tr></thead>
                        <tbody className="divide-y divide-slate-100">{employees.map((employee) => <tr key={employee.id}><td className="p-3 font-medium text-slate-900">{employee.name}</td><td className="p-3">{employee.jabatan ?? '—'}</td><td className="p-3">{employee.kode_absensi ?? '—'}</td><td className="p-3">{employee.email}</td><td className="p-3">{employee.role}</td></tr>)}</tbody>
                    </table>
                    {employees.length === 0 && <p className="py-8 text-center text-slate-500">Belum ada data karyawan.</p>}
                </div>
            </section>
        </main>
    );
}
