# Melbourne Hailstorm — Hail Storm Path

WorldWideView Rust data-source package for `arcgis.91d2a9ff2a2b.l0`.

ArcGIS FeatureServer layer 'Hail Storm Path' from 'Melbourne_Hailstorm'. Path of the severe hailstorm that struck Melbourne on 25/12/2011

- ArcGIS item: https://www.arcgis.com/home/item.html?id=91d2a9ff2a2b44a1aeb672fba4ae8c7c
- Service: https://services.arcgis.com/uH2bZ8EU7r86PYdN/arcgis/rest/services/Melbourne_Hailstorm/FeatureServer
- Layer: `Hail Storm Path` (`esriGeometryPolygon`)
- Owner: `MelbourneBD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
