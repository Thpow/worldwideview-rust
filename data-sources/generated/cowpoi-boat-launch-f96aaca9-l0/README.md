# Cowpoi — Boat Launch

WorldWideView Rust data-source package for `arcgis.f96aaca9f6dc.l0`.

ArcGIS FeatureServer layer 'Boat_Launch' from 'COWPOI'. City of Williston Base Map

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f96aaca9f6dc4dcd8e48989cf3aae015
- Service: https://services2.arcgis.com/cEct75q6PZi92VC0/arcgis/rest/services/COWPOI/FeatureServer
- Layer: `Boat_Launch` (`esriGeometryPoint`)
- Owner: `giswill`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
