# GVLT Parcel (Point-Acreage) — GVLT Land Trust Parcels Project

WorldWideView Rust data-source package for `arcgis.49aba4a2e106.l2`.

ArcGIS FeatureServer layer 'GVLT Land Trust Parcels Project' from 'GVLT Parcel Feature Layer (Point-Acreage)'. A comprehensive map detailing the location of all current land trust parcels under the Gallatin Valley Land Trust. This version contains a global satellite imagery layer, alongside hill shade and a reference layer. Parcel data courtesy of the GVLT. Montana state, county, and public land data from the Montana State Library GIS. Reference layer, hill

- ArcGIS item: https://www.arcgis.com/home/item.html?id=49aba4a2e10640f885e6f33a66edbcd8
- Service: https://services.arcgis.com/9ecg2KpMLcsUv1Oh/arcgis/rest/services/Gallatin_Valley_Land_Trust_Parcel_Map_WFL1/FeatureServer
- Layer: `GVLT Land Trust Parcels Project` (`esriGeometryPoint`)
- Owner: `r73j573_sscmsu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
