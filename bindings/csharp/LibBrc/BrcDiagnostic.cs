namespace LibBrc;

/// <summary>Something worth noting that did not stop reading.</summary>
/// <param name="Kind">What was noticed.</param>
/// <param name="Offset">Offset of the first occurrence.</param>
/// <param name="Channel">The channel concerned, if any.</param>
/// <param name="Count">Number of occurrences.</param>
/// <param name="Detail">Kind-specific detail: the version for <see cref="BrcDiagnosticKind.UnsupportedVersion"/>.</param>
public sealed record BrcDiagnostic(BrcDiagnosticKind Kind, long Offset, uint? Channel, uint Count, long Detail);

/// <summary>The kind of a <see cref="BrcDiagnostic"/>.</summary>
public enum BrcDiagnosticKind
{
    /// <summary>A kind newer than this wrapper.</summary>
    Other = 0,
    /// <summary>The format version is not 2; reading continued as version 2.</summary>
    UnsupportedVersion = 1,
    /// <summary>A string is not valid UTF-8; invalid bytes were replaced with U+FFFD.</summary>
    InvalidUtf8 = 2,
    /// <summary>Values of a channel appeared before its definition.</summary>
    ValueBeforeDefinition = 3,
    /// <summary>A channel was defined again; the later definition was kept.</summary>
    Redefinition = 4,
    /// <summary>The time of a value is earlier than the previous time of the same channel.</summary>
    NonMonotonicTime = 5,
}
