const controlTransition =
  "transition-[border-color,box-shadow,background-color,color] duration-150";

const buttonMotion =
  "min-h-11 shrink-0 whitespace-nowrap transition-[color,background-color,border-color,box-shadow,transform] duration-150 active:translate-y-px focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-offset-2 disabled:cursor-not-allowed disabled:opacity-60 disabled:active:translate-y-0 sm:min-h-0";

export const cardClass =
  "rounded-2xl border border-slate-200/90 bg-white p-5 shadow-sm";

export const inputClass =
  `${controlTransition} w-full min-w-0 rounded-[10px] border border-slate-300 bg-white px-3 py-2 text-sm text-slate-900 outline-none placeholder:text-slate-400 hover:border-slate-400 focus:border-emerald-600 focus:ring-2 focus:ring-emerald-600/15 disabled:cursor-not-allowed disabled:border-slate-200 disabled:bg-slate-100 disabled:text-slate-500`;

export const textareaClass =
  `${controlTransition} w-full min-w-0 rounded-[10px] border border-slate-300 bg-white px-3 py-2 text-sm leading-6 text-slate-900 outline-none placeholder:text-slate-400 hover:border-slate-400 focus:border-emerald-600 focus:ring-2 focus:ring-emerald-600/15 disabled:cursor-not-allowed disabled:border-slate-200 disabled:bg-slate-100 disabled:text-slate-500`;

export const selectClass = `${inputClass} l-select appearance-none pr-9`;

export const primaryButtonClass =
  `inline-flex items-center justify-center gap-2 rounded-[10px] bg-emerald-600 px-4 py-2 text-sm font-semibold text-white shadow-sm hover:bg-emerald-700 hover:shadow-md focus-visible:ring-emerald-600 ${buttonMotion}`;

export const secondaryButtonClass =
  `inline-flex items-center justify-center gap-2 rounded-[10px] border border-slate-300 bg-white px-4 py-2 text-sm font-medium text-slate-700 hover:border-slate-400 hover:bg-slate-50 hover:text-slate-950 focus-visible:ring-emerald-600 ${buttonMotion}`;

export const dangerButtonClass =
  `inline-flex items-center justify-center gap-2 rounded-[10px] bg-rose-600 px-4 py-2 text-sm font-semibold text-white shadow-sm hover:bg-rose-500 hover:shadow-md focus-visible:ring-rose-500 ${buttonMotion}`;

export const smallButtonClass =
  `inline-flex items-center justify-center rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 text-xs font-medium text-slate-700 hover:border-slate-400 hover:bg-slate-50 hover:text-slate-950 focus-visible:ring-emerald-600 ${buttonMotion}`;

export const smallDangerButtonClass =
  `inline-flex items-center justify-center rounded-lg border border-rose-200 bg-white px-2.5 py-1.5 text-xs font-medium text-rose-700 hover:bg-rose-50 focus-visible:ring-rose-500 ${buttonMotion}`;

export const badgeClass =
  "inline-flex items-center whitespace-nowrap rounded-full px-2.5 py-1 text-xs font-medium ring-1 ring-inset ring-slate-900/5";
