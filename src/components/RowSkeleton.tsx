import { Skeleton } from "./ui/skeleton";
export function RowSkeleton() {
  return (
    <div aria-hidden="true" className="flex flex-col gap-5 px-13 py-5">
      <Skeleton className="h-21 w-3/4" />
      <Skeleton className="h-13 w-1/3" />
      <div className="flex items-center gap-8">
        <Skeleton className="size-21 rounded-full" />
        <Skeleton className="h-13 w-1/2" />
      </div>
    </div>
  );
}
