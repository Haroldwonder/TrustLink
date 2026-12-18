import asyncio
from types import SimpleNamespace
from unittest.mock import AsyncMock, Mock, patch
import pytest
from trustlink.event_subscriptions import EventSubscription, subscribe_to_direct_ledger_events
from trustlink.events import LedgerEventWatchOptions


def test_unsubscribe_is_idempotent_and_cancels_tasks():
    async def scenario():
        sub = EventSubscription()
        assert sub.is_active()
        task = asyncio.create_task(asyncio.Event().wait())
        sub._add_task(task)
        await sub.unsubscribe()
        await sub.unsubscribe()
        assert not sub.is_active()
        assert task.cancelled()
    asyncio.run(scenario())


@pytest.mark.parametrize("asynchronous", [False, True])
@pytest.mark.parametrize("topic,address,filters,delivered", [
    ("created", "subject", {"topics": ["created"], "subject": "subject"}, True),
    ("created", "other", {"subject": "subject"}, False),
    ("revoked", "issuer", {"topics": ["created"]}, False),
    ("revoked", "issuer", {"issuer": "issuer"}, True),
    ("revoked", "other", {"issuer": "issuer"}, False),
])
def test_polling_dispatch_and_filters(asynchronous, topic, address, filters, delivered):
    async def scenario():
        server = Mock()
        server.get_latest_ledger.return_value = SimpleNamespace(sequence=10)
        server.get_events.return_value = {"events": [{"id": "event", "ledger": 10, "topics": [topic, address]}]}
        callback = AsyncMock() if asynchronous else Mock()
        tick = asyncio.Event()
        original_sleep = asyncio.sleep
        async def pause(_):
            tick.set()
            await original_sleep(3600)
        with patch("trustlink.event_subscriptions.Server", return_value=server), patch("trustlink.event_subscriptions.asyncio.sleep", pause):
            sub = await subscribe_to_direct_ledger_events(LedgerEventWatchOptions(rpc_url="http://localhost", contract_id="contract", start_ledger=10, **filters), callback)
            await tick.wait()
            await sub.unsubscribe()
        assert callback.call_count == int(delivered)
        if delivered:
            assert callback.call_args.args[0].topic == topic
    asyncio.run(scenario())


@pytest.mark.parametrize("fail_first", [False, True])
def test_cursor_progress_and_callback_failure_recovery(fail_first):
    async def scenario():
        server = Mock()
        server.get_latest_ledger.return_value = SimpleNamespace(sequence=11)
        server.get_events.return_value = {"events": [{"ledger": 11, "topics": ["created", "subject"]}]}
        callback = Mock(side_effect=[ValueError("callback"), None] if fail_first else [None, None])
        original_sleep = asyncio.sleep
        reached = asyncio.Event()
        polls = 0
        async def pause(_):
            nonlocal polls
            polls += 1
            if polls == 1:
                server.get_latest_ledger.return_value = SimpleNamespace(sequence=12)
                await original_sleep(0)
            else:
                reached.set()
                await original_sleep(3600)
        with patch("trustlink.event_subscriptions.Server", return_value=server), patch("trustlink.event_subscriptions.asyncio.sleep", pause):
            sub = await subscribe_to_direct_ledger_events(LedgerEventWatchOptions(rpc_url="http://localhost", start_ledger=10), callback)
            await reached.wait()
            await sub.unsubscribe()
        starts = [c.kwargs["start_ledger"] for c in server.get_events.call_args_list]
        assert starts == ([10, 10] if fail_first else [10, 12])
        assert callback.call_count == 2
    asyncio.run(scenario())
