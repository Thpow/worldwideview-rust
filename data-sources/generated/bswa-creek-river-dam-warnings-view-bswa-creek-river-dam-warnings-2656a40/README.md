# BSWA Creek River Dam Warnings view — BSWA Creek River Dam Warnings

WorldWideView Rust data-source package for `arcgis.2656a4048d22.l0`.

ArcGIS FeatureServer layer 'BSWA_Creek_River_Dam_Warnings' from 'BSWA Creek River Dam Warnings view'. These are Floodwise warning messages that match the BSWA messages sent to BSWA subscribers. Only records with a latest alter date/time in the last two hours are included in the view.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2656a4048d2243dcb0f035b00db323d0
- Service: https://services2.arcgis.com/dEKgZETqwmDAh1rP/arcgis/rest/services/BSWA_Creek_River_Dam_Warnings_view/FeatureServer
- Layer: `BSWA_Creek_River_Dam_Warnings` (`esriGeometryPoint`)
- Owner: `BrisbaneCityCouncil`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
