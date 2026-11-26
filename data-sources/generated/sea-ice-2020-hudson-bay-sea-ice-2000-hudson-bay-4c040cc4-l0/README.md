# Sea Ice 2020 Hudson Bay — Sea Ice 2000 Hudson Bay

WorldWideView Rust data-source package for `arcgis.4c040cc40011.l0`.

ArcGIS FeatureServer layer 'Sea_Ice_2000_Hudson_Bay' from 'Sea_Ice_2020_Hudson_Bay'. Sea Ice extent in July 2020, clipped to the Western and Southern Hudson Bay polar bear subpopulation areas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4c040cc400114233ab4f296163561ab9
- Service: https://services1.arcgis.com/9NvE8jKNWWlDGsUJ/arcgis/rest/services/Sea_Ice_2000_Hudson_Bay/FeatureServer
- Layer: `Sea_Ice_2000_Hudson_Bay` (`esriGeometryPolygon`)
- Owner: `jinyux13_utoronto`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
