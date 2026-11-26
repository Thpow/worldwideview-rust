# CMH 251001 — Amenities Master

WorldWideView Rust data-source package for `arcgis.d042ff2fcce2.l0`.

ArcGIS FeatureServer layer 'Amenities_MASTER' from 'CMH_251001'. Mental Health SVT for amenities for new campus map experience

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d042ff2fcce247c8ab1a48dd92b2280a
- Service: https://services9.arcgis.com/w9x0fkENXvuWZY26/arcgis/rest/services/Mental_Health_view/FeatureServer
- Layer: `Amenities_MASTER` (`esriGeometryPoint`)
- Owner: `TRECS_PUB`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
