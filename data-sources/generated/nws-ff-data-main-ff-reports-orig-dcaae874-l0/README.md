# NWS FF Data — main.ff reports orig

WorldWideView Rust data-source package for `arcgis.dcaae8744659.l0`.

ArcGIS FeatureServer layer 'main.ff_reports_orig' from 'NWS_FF_Data'. Flash Flood Warnings for the 2021 to 2025 monsoon seasons (June to September) downloaded from the Iowa Environmental Mesonet (IEM) NWS Warning Archive

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dcaae87446594524a3bed0bb753fa466
- Service: https://services1.arcgis.com/2exN3kG1f2h7coIQ/arcgis/rest/services/NWS_FF_Data/FeatureServer
- Layer: `main.ff_reports_orig` (`esriGeometryPoint`)
- Owner: `u1427237@utah.edu_UofU`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
