# Lower Columbia Water Trail — Campsites

WorldWideView Rust data-source package for `arcgis.2c158fbb88d4.l0`.

ArcGIS FeatureServer layer 'Campsites' from 'Lower_Columbia_Water_Trail'. The Lower Columbia River Water Trail is a resource for kayakers, canoers, and other paddlers navigating the lower Columbia River.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2c158fbb88d444109de39f7be591eb37
- Service: https://services6.arcgis.com/g8SXAozbYSngoxcz/arcgis/rest/services/Lower_Columbia_Water_Trail/FeatureServer
- Layer: `Campsites` (`esriGeometryPoint`)
- Owner: `kmarcoe_LCEP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
