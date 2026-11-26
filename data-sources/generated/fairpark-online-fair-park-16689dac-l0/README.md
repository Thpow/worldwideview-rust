# FairPark Online — Fair Park

WorldWideView Rust data-source package for `arcgis.16689dacc699.l0`.

ArcGIS FeatureServer layer 'Fair Park' from 'FairPark_ONLINE'. Critical Infrastructure around Fair Park, Dallas

- ArcGIS item: https://www.arcgis.com/home/item.html?id=16689dacc69944e6b834080b0c41cc9b
- Service: https://services6.arcgis.com/7xji3LyqWBR1PC5j/arcgis/rest/services/FairPark_ONLINE/FeatureServer
- Layer: `Fair Park` (`esriGeometryPoint`)
- Owner: `focususa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
