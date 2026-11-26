# Means of Transportation to Work

WorldWideView Rust data-source package for `arcgis.cc10ffcf5392.l0`.

ArcGIS FeatureServer layer 'Means of Transportation to Work' from 'Means of Transportation to Work'. The Means of Transportation to Work tract shapefile can be used within the public, the federal government, rail industry, state DOTs, and academia for routing, mapping and analysis.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cc10ffcf53924deab7a2cd067712c7f9
- Service: https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/NTAD_Means_of_Transportation_to_Work/FeatureServer
- Layer: `Means of Transportation to Work` (`esriGeometryPolygon`)
- Owner: `USDOT_BTS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
