# ATL Buildings — Bridges

WorldWideView Rust data-source package for `arcgis.c84d45ef14a9.l0`.

ArcGIS FeatureServer layer 'Bridges' from 'ATL_Buildings'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c84d45ef14a944ffacb5b166213194e5
- Service: https://services5.arcgis.com/62o2qANhRqripAuB/arcgis/rest/services/ATL_Buildings/FeatureServer
- Layer: `Bridges` (`esriGeometryPolygon`)
- Owner: `mbeavers_aviation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
