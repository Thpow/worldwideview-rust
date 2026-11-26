# Coffee Export Data - IN USE — Coffee Export data

WorldWideView Rust data-source package for `arcgis.b21944e6ad5b.l0`.

ArcGIS FeatureServer layer 'COFFEE_Export_data' from 'COFFEE_Export_Data - IN USE'. Main layer with countries boundaries where all data for coffee exporting countries are stored. In use both in the country metrics and coffee trade map dashboards.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b21944e6ad5b4562bc10cf9611774d1a
- Service: https://services3.arcgis.com/Lgrl6Y40A2puFhbk/arcgis/rest/services/COFFEE_Base_Layer/FeatureServer
- Layer: `COFFEE_Export_data` (`esriGeometryPolygon`)
- Owner: `Verite_AGOL_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
