# Special Protection Areas

WorldWideView Rust data-source package for `arcgis.bc43e7d54a9a.l0`.

ArcGIS FeatureServer layer 'Special Protection Areas' from 'Special Protection Areas'. SPAs in Scotland are classified by Scottish Ministers . These are areas of the most important habitat for rare (listed on Annex I to the Directive) and regularly occurring migratory birds within the European Union.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bc43e7d54a9a49c1a5e72d00a8b7c84e
- Service: https://services1.arcgis.com/LM9GyVFsughzHdbO/arcgis/rest/services/Special_Protection_Areas/FeatureServer
- Layer: `Special Protection Areas` (`esriGeometryPolygon`)
- Owner: `SNH_Maps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
