# Political Boundaries — Villages

WorldWideView Rust data-source package for `arcgis.2d49bab6990a.l0`.

ArcGIS FeatureServer layer 'Villages' from 'Political_Boundaries'. Boundaries of Cities, Townships, Counties, and Villages.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2d49bab6990a43dfb5391f0541160ac7
- Service: https://services5.arcgis.com/ZqUZ99cjRiEOyN05/arcgis/rest/services/Political_Boundaries/FeatureServer
- Layer: `Villages` (`esriGeometryPolygon`)
- Owner: `msp.seocgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
