# Airports: Primary Airports

WorldWideView Rust data-source package for `arcgis.4f537adb136b.l0`.

ArcGIS FeatureServer layer 'Primary Airports' from 'Airports'. Primary and Secondary Airport locations per ADOT determination throughout Arizona as of 2009.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4f537adb136b42b8ad5335208ae2e1fd
- Service: https://services.arcgis.com/SzoH1oFM2apCSkx3/arcgis/rest/services/Airports/FeatureServer
- Layer: `Primary Airports` (`esriGeometryPoint`)
- Owner: `adeq_gisnp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
