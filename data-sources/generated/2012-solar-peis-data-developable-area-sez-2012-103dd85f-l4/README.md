# 2012 Solar PEIS data — developable area sez 2012

WorldWideView Rust data-source package for `arcgis.103dd85fd343.l4`.

ArcGIS FeatureServer layer 'developable_area_sez_2012' from '2012 Solar PEIS data'. Data from BLM's site for 2012 Solar PEIS. https://blmsolar.anl.gov/maps/solar-peis/

- ArcGIS item: https://www.arcgis.com/home/item.html?id=103dd85fd3434d059099c108c8b5f8a7
- Service: https://services1.arcgis.com/IAQQkLXctKHrf8Av/arcgis/rest/services/2012_Solar_PEIS_data/FeatureServer
- Layer: `developable_area_sez_2012` (`esriGeometryPolygon`)
- Owner: `TWSAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
