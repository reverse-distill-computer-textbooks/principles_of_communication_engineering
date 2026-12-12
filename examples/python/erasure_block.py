"""Minimum-distance block decoding with hard bits and explicit erasures.

Each generator row encodes one message bit. Coordinate zero is the least
significant bit; known masks mark observations available to the decoder.
Uniform messages and independent symmetric flips p < 0.5 are assumed.
"""
def codebook(rows, n):
    """Generate at most 2**12 binary codewords and reject rank deficiency."""
    if not 1 <= n <= 63 or not 1 <= len(rows) <= 12:
        raise ValueError("width must be 1..63 and row count 1..12")
    if any(not 0 <= row < 1 << n for row in rows):
        raise ValueError("row outside block")
    words = [0]
    for row in rows:
        words += [word ^ row for word in words]
    if len(set(words)) != len(words):
        raise ValueError("generator is not full rank")
    return words


def decode(received, known, words, n):
    """Return a unique ML message index, or None when tied."""
    if not 1 <= n <= 63 or not words or any(
        not 0 <= x < 1 << n for x in (received, known, *words)
    ):
        raise ValueError("word or mask outside block")
    best = n + 1
    winner = None
    for message, word in enumerate(words):
        d = ((received ^ word) & known).bit_count()
        if d < best:
            best, winner = d, message
        elif d == best:
            winner = None
    return winner


if __name__ == "__main__":
    words = codebook([0b00111, 0b11001], 5)
    print("codewords:", " ".join(f"{w:05b}" for w in words))
    for received, known in ((0b00111, 0b11111), (0b00110, 0b11110),
                            (0b00110, 0b11000), (0b11011, 0b11111)):
        winner = decode(received, known, words, 5)
        print(f"received {received:05b}, known {known:05b}:",
              "ambiguous" if winner is None else f"message {winner}")
