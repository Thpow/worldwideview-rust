# Infrastructure Projects Public Website — Projects

WorldWideView Rust data-source package for `arcgis.6dc3bc74c512.l0`.

ArcGIS FeatureServer layer 'Projects' from 'InfrastructureProjects_PublicWebsite'. A feature layer used to store infrastructure projects.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6dc3bc74c5124b0ab09aa3ac5c9bdaed
- Service: https://services5.arcgis.com/2mOVdIcRtNH2JsSF/arcgis/rest/services/InfrastructureProjects_PublicWebsite/FeatureServer
- Layer: `Projects` (`esriGeometryPolygon`)
- Owner: `Colton.Snelling_OKC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
