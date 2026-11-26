# Wetlands (Wayne County NC-GIS)

WorldWideView Rust data-source package for `arcgis.d8ebf2390e3f.l35`.

ArcGIS FeatureServer layer 'Wetlands' from 'Wetlands'. Polygon showing the current wetlands in Wayne County

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d8ebf2390e3f48daaefd04f94450c58c
- Service: https://services5.arcgis.com/q2nSlChj7QgGTANO/arcgis/rest/services/Wetlands/FeatureServer
- Layer: `Wetlands` (`esriGeometryPolygon`)
- Owner: `WayneCountyNC-GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
