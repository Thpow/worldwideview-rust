# Provincial Flood Hazard Mapping — Cross Sections

WorldWideView Rust data-source package for `arcgis.d760edac3dc0.l0`.

ArcGIS FeatureServer layer 'Cross Sections' from 'Provincial Flood Hazard Mapping'. Province of Alberta Flood Hazard Mapping. Version currently approved in the Town of Canmore Land Use Bylaw and Engineering Design and Construction Guidelines. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d760edac3dc040eb93497e610073b0df
- Service: https://services.arcgis.com/USaXRc3mZF0nhsUu/arcgis/rest/services/FloodHazard2/FeatureServer
- Layer: `Cross Sections` (`esriGeometryPolyline`)
- Owner: `Canmore`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
