# Significant Earthquakes

WorldWideView Rust data-source package for `arcgis.3b013773d019.l0`.

ArcGIS FeatureServer layer 'Significant Earthquakes' from 'Significant Earthquakes'. NCEI/WDS Global Significant Earthquake Database, 2150 BC to Present.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3b013773d0194605aaa659fdec4402a3
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Significant_Earthquakes/FeatureServer
- Layer: `Significant Earthquakes` (`esriGeometryPoint`)
- Owner: `ncei_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
