# Structures View — Structures Test

WorldWideView Rust data-source package for `arcgis.384437786de0.l0`.

ArcGIS FeatureServer layer 'Structures_Test' from 'Structures View'. This core Sustrans dataset shows all of the structures (bridges, tunnels etc) along the NCN

- ArcGIS item: https://www.arcgis.com/home/item.html?id=384437786de04eee8fa3f54c288fd571
- Service: https://services5.arcgis.com/1ZHcUS1lwPTg4ms0/arcgis/rest/services/Structures_View/FeatureServer
- Layer: `Structures_Test` (`esriGeometryPoint`)
- Owner: `kimberley.brathwaite_Sustrans_UK`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
