# Gulf Coast Respiratory Irritation Forecast — nccos habs stations

WorldWideView Rust data-source package for `arcgis.7389a4c8c6e1.l0`.

ArcGIS FeatureServer layer 'nccos_habs_stations' from 'Gulf Coast Respiratory Irritation Forecast'. This dataset contains modeled output from a forecast of respiratory irritation caused by Karenia brevis, commonly referred to as red tide, at individual beach locations along the Florida and Texas coasts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7389a4c8c6e142869e960ee65a1ab6bf
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/nccos_habs_stations/FeatureServer
- Layer: `nccos_habs_stations` (`esriGeometryPoint`)
- Owner: `ncei_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
