# ADRS Station Locations — ADRS Stations

WorldWideView Rust data-source package for `arcgis.2bcfde27f19c.l0`.

ArcGIS FeatureServer layer 'ADRS_Stations' from 'ADRS Station Locations'. Automatic Data Retrieval System (ADRS) stations which automatically collect, process and distribute near real time streamflow, climate and water quality data measured at remote sites.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2bcfde27f19c4f4c9c16d54915d41610
- Service: https://services8.arcgis.com/aCyQID5qQcyrJMm2/arcgis/rest/services/ADRS_Station_Locations/FeatureServer
- Layer: `ADRS_Stations` (`esriGeometryPoint`)
- Owner: `WRMDGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
