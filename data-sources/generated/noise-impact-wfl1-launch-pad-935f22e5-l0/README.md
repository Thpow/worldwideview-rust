# Noise Impact — Launch Pad

WorldWideView Rust data-source package for `arcgis.935f22e5bfd4.l0`.

ArcGIS FeatureServer layer 'Launch_Pad' from 'Noise Impact_WFL1'. Spaceport Feasibility Study for new SpaceX launch site in Boca Chica

- ArcGIS item: https://www.arcgis.com/home/item.html?id=935f22e5bfd4496cb65c7a37ee38b933
- Service: https://services.arcgis.com/8vL8ZFWfQxhb4uIP/arcgis/rest/services/Noise_Impact_WFL1/FeatureServer
- Layer: `Launch_Pad` (`esriGeometryPoint`)
- Owner: `warren.byargeon@g.austincc.edu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
