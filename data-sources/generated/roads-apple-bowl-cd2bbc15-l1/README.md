# Roads — Apple Bowl

WorldWideView Rust data-source package for `arcgis.cd2bbc15732f.l1`.

ArcGIS FeatureServer layer 'Apple Bowl' from 'Roads'. Campground Roads

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cd2bbc15732f4c7b8e6885f340996e63
- Service: https://services3.arcgis.com/PW0geBbVeg8Hr8dn/arcgis/rest/services/Roads/FeatureServer
- Layer: `Apple Bowl` (`esriGeometryPolyline`)
- Owner: `chrsewall`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
