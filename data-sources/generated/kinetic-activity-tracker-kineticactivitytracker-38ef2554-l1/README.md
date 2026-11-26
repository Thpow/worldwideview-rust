# Kinetic Activity Tracker: KineticActivityTracker

WorldWideView Rust data-source package for `arcgis.38ef25548b9a.l1`.

ArcGIS FeatureServer layer 'KineticActivityTracker' from 'Kinetic Activity Tracker'. This dataset is a master list of all high-profile terror attacks that have been conducted around the United States. Incidents will be added to this tracker if they meet the FBI's guidelines for the definition of a terror attack, which are incidents that are "Violent, criminal acts committed by individuals and/or groups to further ideological goals 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=38ef25548b9a49b19c5a23ba77e06a22
- Service: https://services.arcgis.com/OeCRCKr7XFYQNdyJ/arcgis/rest/services/Domestic_Terrorism_Tracker/FeatureServer
- Layer: `KineticActivityTracker` (`esriGeometryPoint`)
- Owner: `s2underground_2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
