import { useCallback, useEffect, useRef, useState } from "react";

export interface IssuerStats { total_issued: number; active: number; revoked: number; expired: number; }
export interface UseIssuerStatsResult {
  data: IssuerStats | null;
  loading: boolean;
  error: Error | null;
  refetch: () => Promise<void>;
}

export function useIssuerStats(issuer: string, fetchStats: (issuer: string) => Promise<IssuerStats>): UseIssuerStatsResult {
  const fetcher = useRef(fetchStats);
  fetcher.current = fetchStats;
  const generation = useRef(0);
  const active = useRef(false);
  const [data, setData] = useState<IssuerStats | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<Error | null>(null);
  const refetch = useCallback(async () => {
    const request = ++generation.current;
    if (!active.current) return;
    setLoading(true);
    setError(null);
    try {
      const result = await fetcher.current(issuer);
      if (active.current && request === generation.current) setData(result);
    } catch (reason) {
      if (active.current && request === generation.current)
        setError(reason instanceof Error ? reason : new Error(String(reason)));
    } finally {
      if (active.current && request === generation.current) setLoading(false);
    }
  }, [issuer]);
  useEffect(() => {
    active.current = true;
    setData(null);
    void refetch();
    return () => { active.current = false; ++generation.current; };
  }, [refetch]);
  return { data, loading, error, refetch };
}
