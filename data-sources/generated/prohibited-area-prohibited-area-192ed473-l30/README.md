# Prohibited Area

WorldWideView Rust data-source package for `arcgis.192ed4734991.l30`.

ArcGIS FeatureServer layer 'Prohibited_Area' from 'Prohibited Area'. A prohibited area is airspace designated for hazardous military activities, such as live weapons training. All aircraft not associated with these activities are restricted from entry. This layer is also used in the military & compatibility portion of the Maryland SmartDG tool.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=192ed4734991409ca11acb3dff419f16
- Service: https://services.arcgis.com/njFNhDsUCentVYJW/arcgis/rest/services/Prohibited_Area/FeatureServer
- Layer: `Prohibited_Area` (`esriGeometryPolygon`)
- Owner: `mdplanning`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
