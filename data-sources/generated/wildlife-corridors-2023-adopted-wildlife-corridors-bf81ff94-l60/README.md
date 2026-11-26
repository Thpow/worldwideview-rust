# Wildlife Corridors 2023 (Adopted) — Wildlife Corridors

WorldWideView Rust data-source package for `arcgis.bf81ff946138.l60`.

ArcGIS FeatureServer layer 'Wildlife Corridors' from 'Wildlife Corridors 2023 (Adopted)'. Wildlife corridors Byron Shire Adopted by council December 2023.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bf81ff946138461d833434fa30eac4a0
- Service: https://services7.arcgis.com/SqbRuGmmUbhRpdi1/arcgis/rest/services/GIS_GISDATA_wildlife_corridors_adopted_2023_v3/FeatureServer
- Layer: `Wildlife Corridors` (`esriGeometryPolygon`)
- Owner: `ras_byron`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
