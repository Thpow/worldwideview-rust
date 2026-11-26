# Cases current — Current Cases

WorldWideView Rust data-source package for `arcgis.2e18a1ca8816.l0`.

ArcGIS FeatureServer layer 'Current Cases' from 'Cases_current'. A feature layer view used in the Community Impact Dashboard to view current case information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2e18a1ca8816418aa2956fae844ba2df
- Service: https://services3.arcgis.com/FvqmbdgeOdN6wKrI/arcgis/rest/services/Cases_current/FeatureServer
- Layer: `Current Cases` (`esriGeometryPolygon`)
- Owner: `pittsfieldgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
