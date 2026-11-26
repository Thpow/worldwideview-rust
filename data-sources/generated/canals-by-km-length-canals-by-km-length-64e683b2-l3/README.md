# Canals by KM Length

WorldWideView Rust data-source package for `arcgis.64e683b21ee5.l3`.

ArcGIS FeatureServer layer 'Canals by KM length' from 'Canals by KM Length'. Line dataset showing canals/waterways by kilometre length on the Trust network as recorded in our master database by Trust engineers/inspectors.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=64e683b21ee54ef99b03b7003ed4f70d
- Service: https://services.arcgis.com/DknzyjEEie5tEW0u/arcgis/rest/services/Canals_by_KM_length_(Lines)/FeatureServer
- Layer: `Canals by KM length` (`esriGeometryPolyline`)
- Owner: `gis_bw`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
