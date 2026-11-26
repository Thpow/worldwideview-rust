# Precipitation StoryMap — Isohyets

WorldWideView Rust data-source package for `arcgis.eba085823459.l1`.

ArcGIS FeatureServer layer 'Isohyets' from 'Precipitation StoryMap'. A Map of Precipitation in Jordan

- ArcGIS item: https://www.arcgis.com/home/item.html?id=eba0858234594300be39a4ac85096124
- Service: https://services1.arcgis.com/eGSDp8lpKe5izqVc/arcgis/rest/services/Precipitation_v3_WFL1/FeatureServer
- Layer: `Isohyets` (`esriGeometryPolyline`)
- Owner: `mdhowlan_UCSDOnline`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
