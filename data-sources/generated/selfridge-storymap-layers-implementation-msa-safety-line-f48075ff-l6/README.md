# Selfridge StoryMap Layers Implementation — MSA safety line

WorldWideView Rust data-source package for `arcgis.f48075ff2b78.l6`.

ArcGIS FeatureServer layer 'MSA_safety_line' from 'Selfridge_StoryMap_Layers_Implementation'. Selfridge CUS implementation plan layers.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f48075ff2b784ef19eb1c76e9b3ba893
- Service: https://services.arcgis.com/pgpW6qJ4VMq85bSI/arcgis/rest/services/Selfridge_StoryMap_Layers_Implementation/FeatureServer
- Layer: `MSA_safety_line` (`esriGeometryPolyline`)
- Owner: `MatrixGeneral`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
