# Restricted Area — Joint Land Use Study Locations

WorldWideView Rust data-source package for `arcgis.b252d0c5f26d.l11`.

ArcGIS FeatureServer layer 'Joint Land Use Study Locations' from 'Restricted Area'. Restricted airspace in relation to Maryland's military installations. This layer is also used in the military & compatibility portion of the Maryland SmartDG tool.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b252d0c5f26d436d98391bdd4ccbd4da
- Service: https://services.arcgis.com/njFNhDsUCentVYJW/arcgis/rest/services/Restricted_Area/FeatureServer
- Layer: `Joint Land Use Study Locations` (`esriGeometryPoint`)
- Owner: `mdplanning`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
