# Arctic ICE

WorldWideView Rust data-source package for `arcgis.c645faf269a2.l149`.

ArcGIS FeatureServer layer 'Median_Ice_Edge_Sep_1981_2020' from 'ARCTIC_ICE'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c645faf269a24357ba720188c5cd4f86
- Service: https://services6.arcgis.com/22wyIskRdsHsTOJF/arcgis/rest/services/ARCTIC_ICE/FeatureServer
- Layer: `Median_Ice_Edge_Sep_1981_2020` (`esriGeometryPolyline`)
- Owner: `ioakat2022`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
