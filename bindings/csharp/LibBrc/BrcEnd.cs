namespace LibBrc;

/// <summary>How reading the records ended.</summary>
/// <param name="Kind">How it ended.</param>
/// <param name="Offset">Offset of the record concerned; 0 for <see cref="BrcEndKind.Complete"/>.</param>
/// <param name="Tag">The unknown tag, for <see cref="BrcEndKind.UnknownTag"/> only.</param>
public sealed record BrcEnd(BrcEndKind Kind, long Offset, uint Tag);

/// <summary>The kind of a <see cref="BrcEnd"/>.</summary>
public enum BrcEndKind
{
    /// <summary>The input ended exactly at a record boundary.</summary>
    Complete = 0,
    /// <summary>The input ended inside a record.</summary>
    Truncated = 1,
    /// <summary>A record has an unknown tag; the records after it cannot be located.</summary>
    UnknownTag = 2,
    /// <summary>A record holds an invalid value.</summary>
    Malformed = 3,
}
