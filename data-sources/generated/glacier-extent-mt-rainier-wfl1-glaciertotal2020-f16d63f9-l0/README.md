# Glacier Extent Mt Rainier — Glacier Total2020

WorldWideView Rust data-source package for `arcgis.f16d63f9629b.l0`.

ArcGIS FeatureServer layer 'GlacierTotal2020' from 'Glacier Extent Mt_ Rainier_WFL1'. All extents were extracted with NDSI on Landsat 5 TM and Landsat 8 OLI scenes (all from the month of September).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f16d63f9629b4e678d1a5f7aacdf5226
- Service: https://services7.arcgis.com/J8RUt0wngjTJEZPP/arcgis/rest/services/Glacier_Extent_Mt__Rainier_WFL1/FeatureServer
- Layer: `GlacierTotal2020` (`esriGeometryPolygon`)
- Owner: `jl30400@georgiasouthern.edu_GA_Southern`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
