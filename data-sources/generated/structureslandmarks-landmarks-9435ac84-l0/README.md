# Structures Landmarks

WorldWideView Rust data-source package for `arcgis.9435ac846e17.l0`.

ArcGIS FeatureServer layer 'Landmarks' from 'StructuresLandmarks'. Buildings, Landmarks and other structures

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9435ac846e1744a5b296166af1e667c6
- Service: https://services6.arcgis.com/KGSRC6TkZVp4aCuQ/arcgis/rest/services/StructuresLandmarks/FeatureServer
- Layer: `Landmarks` (`esriGeometryPoint`)
- Owner: `jmoonheron`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
