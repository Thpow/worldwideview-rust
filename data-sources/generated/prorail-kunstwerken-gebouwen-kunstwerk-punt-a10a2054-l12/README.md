# ProRail Kunstwerken gebouwen — Kunstwerk (punt)

WorldWideView Rust data-source package for `arcgis.a10a205452ca.l12`.

ArcGIS FeatureServer layer 'Kunstwerk (punt)' from 'ProRail Kunstwerken_gebouwen'. Deze feature service bevat kaartlagen m.b.t. kunstwerken en gebouwen.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a10a205452ca48488b544a232cc202a5
- Service: https://maps.prorail.nl/arcgis/rest/services/Kunstwerken_gebouwen/FeatureServer
- Layer: `Kunstwerk (punt)` (`esriGeometryPoint`)
- Owner: `ProRail_content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
