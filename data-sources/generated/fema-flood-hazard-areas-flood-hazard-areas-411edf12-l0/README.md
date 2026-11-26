# FEMA Flood Hazard Areas: Flood Hazard Areas

WorldWideView Rust data-source package for `arcgis.411edf127b9f.l0`.

ArcGIS FeatureServer layer 'Flood Hazard Areas' from 'FEMA Flood Hazard Areas'. FEMA flood hazard areas from the DFIRM database, showing flood zones, special flood hazard areas, and related insurance and elevation information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=411edf127b9f42b08dd4102bb689996b
- Service: https://services.arcgis.com/JMAJrTsHNLrSsWf5/arcgis/rest/services/FEMACache/FeatureServer
- Layer: `Flood Hazard Areas` (`esriGeometryPolygon`)
- Owner: `gdrice_BCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
