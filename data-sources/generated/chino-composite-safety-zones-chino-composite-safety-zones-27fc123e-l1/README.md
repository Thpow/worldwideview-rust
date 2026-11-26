# Chino Composite Safety Zones

WorldWideView Rust data-source package for `arcgis.27fc123ee6c3.l1`.

ArcGIS FeatureServer layer 'Chino_Composite_Safety_Zones' from 'Chino_Composite_Safety_Zones'. Chino Airport Safety Zones within the City of Ontario, as studied by the City of Ontario in 2019. The City of Ontario contracted with the consulting firm Mead & Hunt to study Chino Airport Land Use Compatibility Factors within the City's limits. As part of that effort, the City of Ontario defined safety zones within its boundaries based on the like

- ArcGIS item: https://www.arcgis.com/home/item.html?id=27fc123ee6c341e1b6c5fb4f555e34e7
- Service: https://services3.arcgis.com/hw9dvDTLn0ngkGb1/arcgis/rest/services/Chino_Composite_Safety_Zones/FeatureServer
- Layer: `Chino_Composite_Safety_Zones` (`esriGeometryPolygon`)
- Owner: `kherkewitz_placeworks`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
