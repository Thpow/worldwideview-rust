# Nuclear Detonations — Explosions

WorldWideView Rust data-source package for `arcgis.e4d37e29e46f.l0`.

ArcGIS FeatureServer layer 'Explosions' from 'Nuclear Detonations'. Worldwide Nuclear Detonations of all types. Includes links to Wikipedia as available.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e4d37e29e46f40acba0b1dc719aa99cd
- Service: https://services.arcgis.com/WCO2nS2UODxbS83z/arcgis/rest/services/nuke_explosions2/FeatureServer
- Layer: `Explosions` (`esriGeometryPoint`)
- Owner: `damian`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
