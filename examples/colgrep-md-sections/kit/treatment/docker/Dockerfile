# The study image, the same file for both arms. Only docker/colgrep.gz differs between the two tags
# of the treatment repository, so the arms differ by the binary and by the index it builds at
# /srv/corpus (v2 K2). BASE is Candler's env image. Candler refuses a build context of 64 MiB or
# more, so the binary travels gzipped (17 MB of 148 MB) and the 103 MB of ONNX Runtime 1.23.0 plus
# the LateOn-Code-edge encoder come from the local image colgrep-study-assets:hf (commands.sh
# stage_assets), the same for both arms. Nothing is downloaded at run time.
ARG BASE
FROM ${BASE}
USER root
COPY colgrep.gz /tmp/colgrep.gz
RUN gunzip -c /tmp/colgrep.gz > /usr/local/bin/colgrep && chmod 755 /usr/local/bin/colgrep && rm /tmp/colgrep.gz
COPY --from=colgrep-study-assets:hf /hub /opt/colgrep/hf/hub
COPY --from=colgrep-study-assets:hf /ort /opt/colgrep/hf/ort
COPY pool /srv/corpus
ENV HF_HOME=/opt/colgrep/hf \
    ORT_DYLIB_PATH=/opt/colgrep/hf/ort/libonnxruntime.so \
    COLGREP_DATA_DIR=/opt/env/colgrep/indices
# The index is written by the arm's own binary at the path the runs use (/srv/corpus), under /opt/env:
# the root filesystem is read-only at run time, colgrep takes locks inside the index even for a search,
# and Candler mounts a fresh volume at /opt/env that docker fills from the image, so each run gets a
# writable copy of the baked index with no start step (v2 K2).
RUN mkdir -p /opt/env/colgrep/indices && cd /srv/corpus && colgrep init \
 && chmod -R a+rwX /opt/env/colgrep && chmod -R a-w /srv/corpus
USER agent
