import { Head, useForm } from '@inertiajs/react';

interface Unit {
    id: number;
    nama_unit: string;
}

interface Props {
    units: Unit[];
}

export default function Login({ units }: Props) {
    const form = useForm({
        login: '',
        password: '',
        unit_id: units[0]?.id.toString() ?? '',
        remember: false,
    });

    function submit(event: React.FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.post('/login');
    }

    return (
        <>
            <Head title="Masuk · Sigaji" />
            <main className="flex min-h-screen items-center justify-center bg-slate-100 px-4 py-12">
                <section className="w-full max-w-md rounded-3xl bg-white p-8 shadow-xl shadow-slate-200/70">
                    <p className="text-sm font-semibold uppercase tracking-[0.24em] text-emerald-700">Sigaji</p>
                    <h1 className="mt-3 text-3xl font-bold tracking-tight text-slate-900">Masuk ke akun Anda</h1>
                    <p className="mt-2 text-sm text-slate-600">Pilih unit, lalu masukkan nama atau email dan kata sandi.</p>

                    <form onSubmit={submit} className="mt-8 space-y-5">
                        <label className="block text-sm font-medium text-slate-700">
                            Unit
                            <select
                                value={form.data.unit_id}
                                onChange={(event) => form.setData('unit_id', event.target.value)}
                                className="mt-2 w-full rounded-xl border border-slate-300 px-3 py-2.5"
                                required
                            >
                                {units.map((unit) => <option key={unit.id} value={unit.id}>{unit.nama_unit}</option>)}
                            </select>
                            {form.errors.unit_id && <span className="mt-1 block text-sm text-rose-600">{form.errors.unit_id}</span>}
                        </label>
                        <label className="block text-sm font-medium text-slate-700">
                            Nama atau email
                            <input
                                value={form.data.login}
                                onChange={(event) => form.setData('login', event.target.value)}
                                autoComplete="username"
                                className="mt-2 w-full rounded-xl border border-slate-300 px-3 py-2.5"
                                required
                            />
                            {form.errors.login && <span className="mt-1 block text-sm text-rose-600">{form.errors.login}</span>}
                        </label>
                        <label className="block text-sm font-medium text-slate-700">
                            Kata sandi
                            <input
                                type="password"
                                value={form.data.password}
                                onChange={(event) => form.setData('password', event.target.value)}
                                autoComplete="current-password"
                                className="mt-2 w-full rounded-xl border border-slate-300 px-3 py-2.5"
                                required
                            />
                        </label>
                        <label className="flex items-center gap-2 text-sm text-slate-600">
                            <input type="checkbox" checked={form.data.remember} onChange={(event) => form.setData('remember', event.target.checked)} />
                            Ingat saya
                        </label>
                        <button disabled={form.processing || units.length === 0} className="w-full rounded-xl bg-emerald-700 px-4 py-3 font-semibold text-white hover:bg-emerald-800 disabled:opacity-50">
                            {form.processing ? 'Memeriksa…' : 'Masuk'}
                        </button>
                        {units.length === 0 && <p className="text-sm text-rose-600">Belum ada unit yang bisa dipilih.</p>}
                    </form>
                </section>
            </main>
        </>
    );
}
