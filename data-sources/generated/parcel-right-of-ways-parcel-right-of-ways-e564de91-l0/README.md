# Parcel Right-of-Ways

WorldWideView Rust data-source package for `arcgis.e564de91464a.l0`.

ArcGIS FeatureServer layer 'Parcel Right Of Ways' from 'Parcel Right-of-Ways'. This dataset contains parcel line features that indicate the boundaries of "Right-of-Way" features - namely roads and railways - in San Bernardino County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e564de91464a47858ffd0dc27b18f9d4
- Service: https://services.arcgis.com/aA3snZwJfFkVyDuP/arcgis/rest/services/Parcel_Right_Of_Ways/FeatureServer
- Layer: `Parcel Right Of Ways` (`esriGeometryPolyline`)
- Owner: `SBCountyDPW`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
