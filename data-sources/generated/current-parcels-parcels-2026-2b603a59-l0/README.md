# Current Parcels — Parcels 2026

WorldWideView Rust data-source package for `arcgis.2b603a599a08.l0`.

ArcGIS FeatureServer layer 'Parcels_2026' from 'Current Parcels'. Washington statewide tax parcel data. Updated April 2026.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2b603a599a0842a3b2284c04c8927f35
- Service: https://services.arcgis.com/jsIt88o09Q0r1j8h/arcgis/rest/services/Current_Parcels/FeatureServer
- Layer: `Parcels_2026` (`esriGeometryPolygon`)
- Owner: `WAGeoservices`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
