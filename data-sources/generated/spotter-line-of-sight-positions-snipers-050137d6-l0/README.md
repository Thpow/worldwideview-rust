# Spotter Line of Sight Positions — Snipers

WorldWideView Rust data-source package for `arcgis.050137d6f47a.l0`.

ArcGIS FeatureServer layer 'Snipers' from 'Spotter Line of Sight Positions'. This layer illustrates spotter positions along a protest route as well as a 3D line of sight analysis illustrating which portion of the protest route each spotter can see.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=050137d6f47a415bb0014fdd55c1780a
- Service: https://services1.arcgis.com/fGahaSQSAcHXfi8G/arcgis/rest/services/LOS_WFL/FeatureServer
- Layer: `Snipers` (`esriGeometryPoint`)
- Owner: `AdminModelLE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
