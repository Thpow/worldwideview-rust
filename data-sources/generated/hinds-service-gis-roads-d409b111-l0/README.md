# Hinds Service — gis roads

WorldWideView Rust data-source package for `arcgis.d409b1117313.l0`.

ArcGIS FeatureServer layer 'gis_roads' from 'Hinds_Service'. Hinds_Service

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d409b11173134140981e5394319f629d
- Service: https://services3.arcgis.com/vv3YkTdKe8qzmf0Z/arcgis/rest/services/Hinds_Service/FeatureServer
- Layer: `gis_roads` (`esriGeometryPolyline`)
- Owner: `tsimmons@atlasgeodata.com`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
