# TPS Police Divisions REV — TPS Police Divisions

WorldWideView Rust data-source package for `arcgis.fdd36b8dd954.l0`.

ArcGIS FeatureServer layer 'TPS_POLICE_DIVISIONS' from 'TPS_POLICE_DIVISIONS_REV'. This Feature Service represents TPS Police Divisions and is accurate as of Jan 1st 2022 post 55/54 division merge. This dataset is based on the City of Toronto road centreline.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fdd36b8dd9544c97b926958f3eb8cb98
- Service: https://services.arcgis.com/S9th0jAJ7bqgIRjw/arcgis/rest/services/TPS_POLICE_DIVISIONS_REV/FeatureServer
- Layer: `TPS_POLICE_DIVISIONS` (`esriGeometryPolygon`)
- Owner: `TorontoPoliceService`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
