# ME-JEPA-Code.v2 oracle image. Everything a run needs is inside; runs use --network none.
FROM python@sha256:44cf1793efa7c7a476bb0f2cff81443f4a072c90c1cb127e2924933daa3e8c64
ENV PYTHONHASHSEED=0 PYTHONDONTWRITEBYTECODE=1 PIP_NO_CACHE_DIR=1 PIP_DISABLE_PIP_VERSION_CHECK=1 TZ=UTC LC_ALL=C.UTF-8
RUN pip install pytest==8.3.4 pytest-timeout==2.3.1 freezegun==1.5.1 six==1.17.0 pytz==2024.2 simplejson==3.19.3
COPY packages.txt fetch_corpus.py /build/
RUN python /build/fetch_corpus.py /build/packages.txt /corpus
COPY fixtures /corpus/_fixtures
COPY harness_plugin.py runner.py mutate.py /harness/
RUN python /harness/runner.py --register-fixtures && pip freeze > /corpus/pip_freeze.txt
WORKDIR /tmp
