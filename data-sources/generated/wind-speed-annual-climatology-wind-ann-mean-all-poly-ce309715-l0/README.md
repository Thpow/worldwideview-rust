# Wind Speed Annual Climatology — wind ann mean all poly

WorldWideView Rust data-source package for `arcgis.ce309715706a.l0`.

ArcGIS FeatureServer layer 'wind_ann_mean_all_poly' from 'Wind Speed Annual Climatology'. Annual mean climatology for wind speed (m/s). Climatology created using AVISO wave data for years 2007 through 2016.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ce309715706a45638e5cf69e624964fe
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/WindSpeedMean/FeatureServer
- Layer: `wind_ann_mean_all_poly` (`esriGeometryPolygon`)
- Owner: `nccos_msp_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
