# Maryland_Counties: Maryland_Counties

WorldWideView Rust data-source package for `arcgis.df5323a6a466.l0`.

ArcGIS FeatureServer layer 'Maryland_Counties' from 'Maryland_Counties'. Provides Maryland's county borders including Baltimore City.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=df5323a6a466450eabea6e5b22509a29
- Service: https://services.arcgis.com/njFNhDsUCentVYJW/arcgis/rest/services/Maryland_Counties/FeatureServer
- Layer: `Maryland_Counties` (`esriGeometryPolygon`)
- Owner: `DisabledUserContent`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
