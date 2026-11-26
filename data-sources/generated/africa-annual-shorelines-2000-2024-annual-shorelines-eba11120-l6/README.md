# Annual Shorelines

WorldWideView Rust data-source package for `arcgis.eba11120e382.l6`.

ArcGIS FeatureServer layer 'Annual Shorelines' from 'Africa Annual Shorelines (2000-2024)'. Continental dataset documenting two decades of coastal change across Africa. This layer represents the annual median or ‘most representative’ position of the shoreline at approximately mean sea level tide (0 m Above Mean Sea Level) for each year from 2000 to Present. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=eba11120e3824363ad04234c1a6850fe
- Service: https://services8.arcgis.com/oTalEaSXAuyNT7xf/arcgis/rest/services/Annual_Shorelines/FeatureServer
- Layer: `Annual Shorelines` (`esriGeometryPolyline`)
- Owner: `DigitalEarthAfrica`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
