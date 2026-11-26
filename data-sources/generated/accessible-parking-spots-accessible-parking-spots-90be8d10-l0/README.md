# Accessible Parking Spots: Accessible Parking Spots

WorldWideView Rust data-source package for `arcgis.90be8d1040e5.l0`.

ArcGIS FeatureServer layer 'Accessible Parking Spots' from 'Accessible Parking Spots'. The Accessible Parking Spots dataset provides an approximate location for all known on-street Accessible Parking spaces within HRM.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=90be8d1040e54793a29a80d1f94d942e
- Service: https://services2.arcgis.com/11XBiaBYA9Ep0yNJ/arcgis/rest/services/Accessible_Parking_Spots/FeatureServer
- Layer: `Accessible Parking Spots` (`esriGeometryPoint`)
- Owner: `opendata_HRM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
