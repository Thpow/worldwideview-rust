# Edmonton SCT — Edmonton Transit

WorldWideView Rust data-source package for `arcgis.c77c04aa981e.l0`.

ArcGIS FeatureServer layer 'Edmonton_Transit' from 'Edmonton_SCT'. Edmonton

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c77c04aa981e4d778067f5c56bf1f24a
- Service: https://services.arcgis.com/3wgo1qnFL7YLB8lT/arcgis/rest/services/Edmonton_SCT/FeatureServer
- Layer: `Edmonton_Transit` (`esriGeometryPoint`)
- Owner: `ubhir_McMaster`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
