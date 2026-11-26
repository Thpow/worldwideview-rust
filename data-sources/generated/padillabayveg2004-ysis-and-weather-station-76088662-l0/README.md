# Padilla Bay Veg2004 — YSIs and Weather Station

WorldWideView Rust data-source package for `arcgis.760886623a19.l0`.

ArcGIS FeatureServer layer 'YSIs and Weather Station' from 'PadillaBayVeg2004'. These polygons represent habitat classes for the intertidal lands of the Padilla Bay National Estuarine Research Reserve. Padilla Bay hosts extensive eelgrasss (Zostera) meadows in a mosaic network of subtidal channnels and fringing salt marsh.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=760886623a19493fb07171e6f585ed38
- Service: https://services.arcgis.com/6lCKYNJLvwTXqrmp/arcgis/rest/services/PadillaBayVeg2004/FeatureServer
- Layer: `YSIs and Weather Station` (`esriGeometryPoint`)
- Owner: `sshull@padillabay.gov_waecy`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
