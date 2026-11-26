# Freight Rail (3D) — North American Rail Network Lines

WorldWideView Rust data-source package for `arcgis.4de325e14afb.l0`.

ArcGIS FeatureServer layer 'North American Rail Network Lines' from 'Freight Rail (3D)'. The North American Rail Network (NARN) Rail Lines: Class I Freight Railroads View dataset is from the Federal Railroad Administration (FRA) and is part of the U.S. Department of Transportation (USDOT)/Bureau of Transportation Statistics (BTS) National Transportation Atlas Database (NTAD). This dataset is a subset of the NARN Rail Lines dataset that

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4de325e14afb489b8d1cc076ef61acbb
- Service: https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/NTAD_North_American_Rail_Network_Lines_Class_I_Railroads/FeatureServer
- Layer: `North American Rail Network Lines` (`esriGeometryPolyline`)
- Owner: `layermanager`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
