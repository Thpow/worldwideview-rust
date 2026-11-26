# Google Earth basemap — LH data snowstakes

WorldWideView Rust data-source package for `arcgis.ba09d928dcad.l20`.

ArcGIS FeatureServer layer 'LH data snowstakes ' from 'Google Earth basemap_WFL1'. Google Earth Satellite basemap in CRS WGS 84 / Pseudo-Mercator (EPSG:3857).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ba09d928dcad40cb826169a9f2d7c547
- Service: https://services1.arcgis.com/8DJsAMKuU5pXLFcd/arcgis/rest/services/Google_Earth_basemap_WFL1/FeatureServer
- Layer: `LH data snowstakes ` (`esriGeometryPoint`)
- Owner: `itcrews_flc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
