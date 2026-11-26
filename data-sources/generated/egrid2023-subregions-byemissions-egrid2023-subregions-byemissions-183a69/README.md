# eGRID2023 Subregions byEmissions

WorldWideView Rust data-source package for `arcgis.183a6930cda8.l0`.

ArcGIS FeatureServer layer 'eGRID2023_Subregions_byEmissions' from 'eGRID2023_Subregions_byEmissions'. This feature layer displays the boundaries of U.S. national electric grid subregions and their related emissions intensities. It is being used as a heatmap of emissions rates across the different grid subregions.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=183a6930cda8493fb7c9d19f5a6caf4e
- Service: https://services.arcgis.com/u2lwe9zFvnPuAwZs/arcgis/rest/services/eGRID2023_Subregions_byEmissions/FeatureServer
- Layer: `eGRID2023_Subregions_byEmissions` (`esriGeometryPolygon`)
- Owner: `rb2564_NAU`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
