namespace LibBrc;

/// <summary>Parses the <c>.brc</c> recordings of the Car Scanner OBD-II app.</summary>
public static class Brc
{
    /// <summary>Parses a whole recording held in memory.</summary>
    /// <remarks>
    /// Problems after the header do not throw; they are reported by
    /// <see cref="BrcRecording.End"/> and <see cref="BrcRecording.Diagnostics"/>.
    /// </remarks>
    /// <exception cref="BrcException">The header cannot be read.</exception>
    public static BrcRecording Parse(ReadOnlySpan<byte> data) => throw new NotImplementedException();

    /// <summary>Reads a file and parses it with <see cref="Parse"/>.</summary>
    /// <exception cref="BrcException">The header cannot be read.</exception>
    public static BrcRecording ParseFile(string path) => throw new NotImplementedException();
}
