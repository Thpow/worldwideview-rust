# MOTT Regions 16

WorldWideView Rust data-source package for `arcgis.9b20a7a2d75e.l0`.

ArcGIS FeatureServer layer 'MOTT_Regions_16' from 'MOTT_Regions_16'. Massachusetts Office of Travel and Tourism (MOTT) Regions, modified by MA Dept of Agricultural Resources, so that the Mohawk Trail is a polygon.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9b20a7a2d75e4b35a5089cd96c5f9fa6
- Service: https://services1.arcgis.com/7iJyYTjCtKsZS1LR/arcgis/rest/services/MOTT_Regions_16/FeatureServer
- Layer: `MOTT_Regions_16` (`esriGeometryPolygon`)
- Owner: `Evan.Marshall`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
