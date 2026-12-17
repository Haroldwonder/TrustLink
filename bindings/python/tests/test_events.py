from pathlib import Path
import re
import pytest
from trustlink.events import EventTopics


def test_topics_are_unique_lowercase_short_symbols():
    topics = EventTopics.all_topics()
    assert topics
    assert len(topics) == len(set(topics))
    assert all(0 < len(t.encode()) <= 9 and t == t.lower() for t in topics)


@pytest.mark.parametrize("topic", EventTopics.all_topics())
def test_validation_is_case_sensitive(topic):
    assert EventTopics.is_valid_topic(topic)
    assert not EventTopics.is_valid_topic(topic.upper())
    assert not EventTopics.is_valid_topic("unknown")


def test_contract_topics_are_exposed():
    source = Path(__file__).resolve().parents[3] / "src" / "events.rs"
    emitted = set(re.findall(r'symbol_short!\("([^"\n]+)"\)', source.read_text()))
    assert emitted <= set(EventTopics.all_topics())
