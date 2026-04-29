"""Origin baseline for calculator-api-go Milestone 1.

This test file is run against the FastAPI origin (`server.py`) to capture
behavioral baselines for the entities that exist in BOTH origin and target:

  - POST /add  happy paths (positive ints, negatives, floats, mixed, zeros)
  - POST /add  with malformed JSON body  (origin returns 422, target returns 400 —
              both reject; status codes differ which we'll capture as a comparison note)

target_only entities (GET /healthz, unknown-field rejection, /subtract 404)
are NOT included here because the origin has different behavior by design,
not because of a bug — they are validated against the spec only.
"""

import os

import pytest
import requests

PORT = os.environ.get("PORT", "8000")
BASE_URL = f"http://localhost:{PORT}"


@pytest.fixture(autouse=True)
def health_check():
    """Confirm the origin app is reachable before running tests.

    The FastAPI origin has no /healthz, but /calculations always exists
    (returns [] on a fresh DB) and is used as the origin healthcheck probe.
    """
    resp = requests.get(f"{BASE_URL}/calculations", timeout=5)
    assert resp.status_code == 200, f"origin healthcheck failed: {resp.status_code}"


class TestAddHappyPathOrigin:
    """POST /add — origin baseline."""

    def test_add_positive_integers(self):
        resp = requests.post(f"{BASE_URL}/add", json={"a": 3, "b": 5}, timeout=5)
        assert resp.status_code == 200
        body = resp.json()
        assert "result" in body
        assert float(body["result"]) == 8.0

    def test_add_negative_numbers(self):
        resp = requests.post(f"{BASE_URL}/add", json={"a": -7, "b": -3}, timeout=5)
        assert resp.status_code == 200
        body = resp.json()
        assert float(body["result"]) == -10.0

    def test_add_floats(self):
        resp = requests.post(f"{BASE_URL}/add", json={"a": 1.5, "b": 2.25}, timeout=5)
        assert resp.status_code == 200
        body = resp.json()
        assert float(body["result"]) == pytest.approx(3.75)

    def test_add_mixed_sign(self):
        resp = requests.post(f"{BASE_URL}/add", json={"a": 10, "b": -4}, timeout=5)
        assert resp.status_code == 200
        body = resp.json()
        assert float(body["result"]) == 6.0

    def test_add_zeros(self):
        resp = requests.post(f"{BASE_URL}/add", json={"a": 0, "b": 0}, timeout=5)
        assert resp.status_code == 200
        body = resp.json()
        assert float(body["result"]) == 0.0


class TestAddInvalidBodyOrigin:
    """POST /add — origin baseline for malformed input."""

    def test_add_malformed_json(self):
        resp = requests.post(
            f"{BASE_URL}/add",
            data="this is not json{{",
            headers={"Content-Type": "application/json"},
            timeout=5,
        )
        # FastAPI/Pydantic returns 422 for malformed JSON or schema violations.
        assert resp.status_code in (400, 422)
        body = resp.json()
        assert "detail" in body
