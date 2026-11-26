# Glacier National Park Trails — trails public

WorldWideView Rust data-source package for `arcgis.4c7190ee6991.l0`.

ArcGIS FeatureServer layer 'trails_public' from 'Glacier National Park Trails'. This data set contains the designated trail network within Glacier National Park, Montana. These data represent the latest revision to official and mapped hiking trails in Glacier. The data set is based on USGS 7.5 minute topographic mapping published in 1968. Since 1997, Glacier National Park staff have re-mapped much of Glacier's 700+ mile trail 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4c7190ee69914d6bb66592607f8042b1
- Service: https://services2.arcgis.com/DRQySz3VhPgOv7Bo/arcgis/rest/services/Glacier_National_Park_Trails/FeatureServer
- Layer: `trails_public` (`esriGeometryPolyline`)
- Owner: `CN0401@mt.gov_MTDNRC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
