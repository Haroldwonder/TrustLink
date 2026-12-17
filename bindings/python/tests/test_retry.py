import asyncio
from unittest.mock import AsyncMock, Mock, call, patch
import pytest
from trustlink._retry import with_retry, with_retry_async


@pytest.mark.parametrize("asynchronous", [False, True])
@pytest.mark.parametrize("outcomes, expected_delays", [
    ([ConnectionError("first"), 7], [0.01]),
    ([TimeoutError("one"), TimeoutError("two"), 7], [0.01, 0.02]),
])
def test_retry_success_and_backoff(asynchronous, outcomes, expected_delays):
    fn = AsyncMock(side_effect=outcomes) if asynchronous else Mock(side_effect=outcomes)
    sleeper = AsyncMock() if asynchronous else Mock()
    target = "trustlink._retry.asyncio.sleep" if asynchronous else "trustlink._retry.time.sleep"
    with patch(target, sleeper):
        if asynchronous:
            result = asyncio.run(with_retry_async(fn, base_ms=10, jitter=0))
        else:
            result = with_retry(fn, base_ms=10, jitter=0)
    assert result == 7
    assert sleeper.call_args_list == [call(d) for d in expected_delays]


@pytest.mark.parametrize("asynchronous", [False, True])
@pytest.mark.parametrize("transient", [False, True])
def test_retry_raises_last_error_or_stops_immediately(asynchronous, transient):
    error = ConnectionError("offline") if transient else ValueError("invalid")
    fn = AsyncMock(side_effect=error) if asynchronous else Mock(side_effect=error)
    sleeper = AsyncMock() if asynchronous else Mock()
    target = "trustlink._retry.asyncio.sleep" if asynchronous else "trustlink._retry.time.sleep"
    with patch(target, sleeper), pytest.raises(type(error)) as caught:
        if asynchronous:
            asyncio.run(with_retry_async(fn, base_ms=1, jitter=0))
        else:
            with_retry(fn, base_ms=1, jitter=0)
    assert caught.value is error
    assert fn.call_count == (3 if transient else 1)
    assert sleeper.call_count == (2 if transient else 0)
