# Grassland Obligate Nesting Zones — Grassland Obligate Nesting Areas

WorldWideView Rust data-source package for `arcgis.42d249c0277d.l0`.

ArcGIS FeatureServer layer 'Grassland Obligate Nesting Areas' from 'Grassland Obligate Nesting Zones'. Collector map to communicate grassland obligate nesting zones to the Livestock Team. Early in the season, probable and possible zones will be indicated. As the nesting season proceeds, zones will be narrowed down to those required to protect nests.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=42d249c0277d4c65a845e4e612e476d9
- Service: https://services5.arcgis.com/m2G1HX6mtf0Iwoos/arcgis/rest/services/Grassland_Obligate_Nesting_Zones/FeatureServer
- Layer: `Grassland Obligate Nesting Areas` (`esriGeometryPolygon`)
- Owner: `elijahg@stonebarnscenter.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
