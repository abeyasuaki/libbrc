namespace LibBrc;

/// <summary>Thrown when a recording cannot be parsed.</summary>
public sealed class BrcException : Exception
{
    internal BrcException(BrcErrorCode code, long offset, string message)
        : base(message)
    {
        Code = code;
        Offset = offset;
    }

    /// <summary>What went wrong.</summary>
    public BrcErrorCode Code { get; }

    /// <summary>Offset of the invalid field, for <see cref="BrcErrorCode.InvalidHeader"/>; otherwise 0.</summary>
    public long Offset { get; }
}

/// <summary>The reason of a <see cref="BrcException"/>; the values follow <c>brc_status</c>.</summary>
public enum BrcErrorCode
{
    /// <summary>A required argument is missing.</summary>
    InvalidArgument = 1,
    /// <summary>Memory could not be allocated.</summary>
    NoMemory = 2,
    /// <summary>The input is empty.</summary>
    Empty = 3,
    /// <summary>The input is not a <c>.brc</c> file.</summary>
    NotBrc = 4,
    /// <summary>The input ends inside the header.</summary>
    TruncatedHeader = 5,
    /// <summary>A header field is invalid.</summary>
    InvalidHeader = 6,
    /// <summary>The item was not found.</summary>
    NotFound = 7,
    /// <summary>An index or time is out of range.</summary>
    OutOfRange = 8,
}
