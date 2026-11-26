# Automated Weather Observing System (AWOS) — AWOS Data

WorldWideView Rust data-source package for `arcgis.df42a260342f.l0`.

ArcGIS FeatureServer layer 'AWOS Data' from 'Automated Weather Observing System (AWOS)'. Live Automated Weather Observing System (AWOS) data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=df42a260342f443394c4380e6b1aec5b
- Service: https://services.arcgis.com/8lRhdTsQyJpO52F1/arcgis/rest/services/AWOS_Data_View/FeatureServer
- Layer: `AWOS Data` (`esriGeometryPoint`)
- Owner: `IowaDOT_SODA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
