# Oil Sands Wells with Core Descriptions — Well Locations POINT

WorldWideView Rust data-source package for `arcgis.7eaad3f78966.l0`.

ArcGIS FeatureServer layer 'Well_Locations__POINT' from 'Oil Sands Wells with Core Descriptions'. This dataset comprises basic well identification and location information for wells from which core from the Athabasca and Cold Lake Oil Sands areas was studied, linked to raster images of individual annotated core descriptions and geophysical logs.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7eaad3f7896647abb733d163bd2ae3d4
- Service: https://services2.arcgis.com/jQV6VMr2Loovu7GU/arcgis/rest/services/Oil_Sands_Wells/FeatureServer
- Layer: `Well_Locations__POINT` (`esriGeometryPoint`)
- Owner: `alberta-geological-survey`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
