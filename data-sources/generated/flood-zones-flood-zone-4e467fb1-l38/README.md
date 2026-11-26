# Flood Zones — Flood Zone

WorldWideView Rust data-source package for `arcgis.4e467fb15983.l38`.

ArcGIS FeatureServer layer 'Flood Zone' from 'Flood Zones'. Floodways, 100-year, and 500-year flood zones in Wayne County, NC.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4e467fb159834c6c815e719d2b40dab6
- Service: https://services5.arcgis.com/q2nSlChj7QgGTANO/arcgis/rest/services/Flood_Zones/FeatureServer
- Layer: `Flood Zone` (`esriGeometryPolygon`)
- Owner: `WayneCountyNC-GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
