# Airport Safety Overlay: AirportSafetyOverlay

WorldWideView Rust data-source package for `arcgis.2bccc0a39f01.l4`.

ArcGIS FeatureServer layer 'AirportSafetyOverlay' from 'Airport Safety Overlay'. Polygons depicting the Airport Safety Overlay of Grant County, Washington airports.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2bccc0a39f014795b213d82e0e033229
- Service: https://services2.arcgis.com/hQZvdtFxRzJpMtdS/arcgis/rest/services/Airport_Safety_Overlay/FeatureServer
- Layer: `AirportSafetyOverlay` (`esriGeometryPolygon`)
- Owner: `Admin_GrantCoWA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
