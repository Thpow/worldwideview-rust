# Critical Habitat for Threatened and Endangered Species — Final Critical Habitat Features

WorldWideView Rust data-source package for `arcgis.9d0965dae6a6.l0`.

ArcGIS FeatureServer layer 'Final Critical Habitat Features' from 'Critical Habitat for Threatened and Endangered Species'. This National Geospatial Data Asset (NGDA) dataset, shared as a U.S. Fish and Wildlife Service (FWS) feature layer, displays proposed and designated critical habitat under the U.S. Endangered Species Act. This layer is using a current federal service as its source.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9d0965dae6a64f38b1af80c2f7ea2efe
- Service: https://services.arcgis.com/QVENGdaPbd4LUkLV/arcgis/rest/services/USFWS_Critical_Habitat/FeatureServer
- Layer: `Final Critical Habitat Features` (`esriGeometryPolygon`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
