# Airport Clearance Layer

WorldWideView Rust data-source package for `arcgis.c8fb3b1e60d4.l0`.

ArcGIS FeatureServer layer 'AirportClearanceLayer' from 'Airport Clearance Layer '. This layer displays the airport clearance zoning for Orange and Gordonsville airport

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c8fb3b1e60d44746982dfdb8ee69ef55
- Service: https://services8.arcgis.com/QlNjtMU89yOFWrJ8/arcgis/rest/services/Airport_Clearance_Layer_Fin/FeatureServer
- Layer: `AirportClearanceLayer` (`esriGeometryPolygon`)
- Owner: `support_civicvanguard`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
