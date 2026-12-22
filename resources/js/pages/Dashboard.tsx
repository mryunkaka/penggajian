import { Head, router } from '@inertiajs/react';

interface Props {
    name: string;
    unitId: number;
    employees: number;
    attendance: number;
    payroll: number;
}

export default function Dashboard({ name, employees, attendance, payroll }: Props) {
    const stats = [
        { label: 'Karyawan', value: employees.toLocaleString('id-ID') },
        { label: 'Catatan absensi', value: attendance.toLocaleString('id-ID') },
        { label: 'Total gaji tersimpan', value: new Intl.NumberFormat('id-ID', { style: 'currency', currency: 'IDR', maximumFractionDigits: 0 }).format(payroll) },
    ];

    return (
        <>
            <Head title="Dashboard · Sigaji" />
            <main className="min-h-screen bg-slate-100 px-4 py-8 sm:px-8">
                <div className="mx-auto max-w-6xl">
                    <header className="flex flex-wrap items-center justify-between gap-4">
                        <div>
                            <p className="text-sm font-semibold uppercase tracking-[0.24em] text-emerald-700">Sigaji</p>
                            <h1 className="mt-2 text-3xl font-bold tracking-tight text-slate-900">Dashboard</h1>
                            <p className="mt-1 text-slate-600">Selamat datang, {name}.</p>
                        </div>
                        <button onClick={() => router.post('/logout')} className="rounded-xl border border-slate-300 bg-white px-4 py-2 font-semibold text-slate-700 hover:bg-slate-50">
                            Keluar
                        </button>
                    </header>
                    <section className="mt-8 grid gap-4 md:grid-cols-3">
                        {stats.map((stat) => (
                            <article key={stat.label} className="rounded-2xl bg-white p-6 shadow-sm">
                                <p className="text-sm font-medium text-slate-500">{stat.label}</p>
                                <p className="mt-3 text-2xl font-bold text-slate-900">{stat.value}</p>
                            </article>
                        ))}
                    </section>
                    <p className="mt-8 text-sm text-slate-500">Ringkasan ini mencakup seluruh data pada unit Anda. Modul payroll, absensi, dan pengelolaan pengguna sedang dalam migrasi.</p>
                </div>
            </main>
        </>
    );
}
