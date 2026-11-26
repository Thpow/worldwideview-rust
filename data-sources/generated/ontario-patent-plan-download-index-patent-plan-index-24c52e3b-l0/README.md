# Ontario Patent Plan Download Index — Patent Plan Index

WorldWideView Rust data-source package for `arcgis.24c52e3b9f9e.l0`.

ArcGIS FeatureServer layer 'Patent Plan Index' from 'Ontario Patent Plan Download Index'. Scanned patent plan maps from the Archives of Ontario are available for download along with georeferenced copies of the plans. This includes cropped and non cropped images georeferenced in UTM. World files are also available for download.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=24c52e3b9f9e4580ad3b0e9aa9dc85c4
- Service: https://services1.arcgis.com/9NvE8jKNWWlDGsUJ/arcgis/rest/services/Ontario_Patent_Plan_Index_WFL1/FeatureServer
- Layer: `Patent Plan Index` (`esriGeometryPolygon`)
- Owner: `fortinm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
