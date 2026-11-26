# Electricity Grid Network

WorldWideView Rust data-source package for `arcgis.73a74146375c.l0`.

ArcGIS FeatureServer layer 'Electricity_Grid_Network' from 'Electricity Grid Network'. This feature service provides a continent-wide reference of the electricity grid network within Africa. This dataset is a trimmed version of the original that is queried to only be what is currently existing and operating, with over 56,000 features. Originally retrieved February 9th, 2026.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=73a74146375c4431a59cd61754afc3d6
- Service: https://services6.arcgis.com/ra8qaiRN1rGmah0Y/arcgis/rest/services/Electricity_Grid_Network/FeatureServer
- Layer: `Electricity_Grid_Network` (`esriGeometryPolyline`)
- Owner: `unidosib_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
