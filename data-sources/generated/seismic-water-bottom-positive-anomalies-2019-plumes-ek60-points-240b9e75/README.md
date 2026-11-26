# Seismic Water-Bottom Positive Anomalies 2019 — plumes EK60 points

WorldWideView Rust data-source package for `arcgis.240b9e752b3e.l2`.

ArcGIS FeatureServer layer 'plumes_EK60_points' from 'Seismic Water-Bottom Positive Anomalies 2019'. Water-bottom (seafloor) seismic positive amplitude anomalies in the northern Gulf. Positive anomalies are reflections from calcium carbonate substrate produced by chemosynthetic bacteria, as of June 2019. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=240b9e752b3e4e2083db4470f26ff359
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/BOEM_Seafloor_Anomalies_June_2019/FeatureServer
- Layer: `plumes_EK60_points` (`esriGeometryPoint`)
- Owner: `ncei_cds_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
