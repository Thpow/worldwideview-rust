# Volcano Eruptions

WorldWideView Rust data-source package for `arcgis.5693446bc365.l0`.

ArcGIS FeatureServer layer 'Volcano_Eruptions' from 'Volcano Eruptions 2000-2015'. Volcano Eruptions 2000-2015

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5693446bc3654226b4158271717075f3
- Service: https://services.arcgis.com/As5CFN3ThbQpy8Ph/arcgis/rest/services/Volcano_Eruptions/FeatureServer
- Layer: `Volcano_Eruptions` (`esriGeometryPoint`)
- Owner: `EsriCanadaEducation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
